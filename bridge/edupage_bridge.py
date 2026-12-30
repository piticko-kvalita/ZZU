"""Read-only EduPage adapter. One school, one teacher and one year per process."""
import contextlib
import json
import re
import sys
import time
from datetime import datetime
from urllib.parse import urlsplit
from collections import defaultdict
from edupage_api import Edupage
from edupage_api.attendance import Attendance
from edupage_api.exceptions import MissingDataException
from requests.exceptions import RequestException


class Problem(Exception):
    pass


class InvalidPlan(Problem):
    pass


class ExpiredSession(Problem):
    pass


def school_id(value):
    name = value.strip().lower().removesuffix(".edupage.org")
    if not re.fullmatch(r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?", name):
        raise Problem("Zadejte školní subdoménu, například zsnovak.")
    return name


def restrict(session):
    send = session.send

    def checked(request, **kwargs):
        url = urlsplit(request.url)
        if (url.scheme != "https" or not (url.hostname or "").endswith(".edupage.org")
                or url.port not in (443, None) or url.username is not None):
            raise Problem("Nepovolené přesměrování mimo EduPage.")
        response = send(request, **kwargs)
        if response.status_code == 401 or (
                url.path.startswith(("/dashboard/", "/rpr/"))
                and urlsplit(response.url).path.startswith("/login/")):
            raise ExpiredSession("Přihlášení vypršelo.")
        if response.status_code == 429:
            raise Problem("EduPage omezilo dotazy. Zkuste to později.")
        return response

    session.send = checked


def roster(api, pupils):
    classes = api.get_classes() or []
    if not classes:
        raise Problem("Účet nemá dostupné třídy.")
    counts = defaultdict(set)
    for student in api.get_all_students() or []:
        if student.person_id is not None and student.class_id is not None:
            counts[student.class_id].add(student.person_id)
            label = " ".join((getattr(student, "name_short", "") or "").split())
            pupils[student.class_id][str(student.person_id)] = label[:80]
    names = {}
    result = []
    for c in classes:
        name = (c.short or c.name or "").strip()
        n = len(counts[c.class_id])
        if not name or not n or len(name) > 16 or not name.isprintable():
            continue
        if name.casefold() in names:
            raise Problem("Více tříd má stejnou zkratku. Zadejte je ručně.")
        names[name.casefold()] = c.class_id
        result.append(dict(name=name, total=n, id=c.class_id))
    if not result:
        raise Problem("Počty žáků nejsou dostupné. Zadejte je ručně.")
    return sorted(result, key=lambda x: x["name"])


def periods(value):
    result = set()
    for part in value.replace("–", "-").split(","):
        match = re.fullmatch(r"\s*(\d{1,2})\s*(?:-\s*(\d{1,2}))?\s*", part)
        if not match:
            raise Problem("Zadejte hodiny např. 2–4 nebo 2, 4.")
        a, b = int(match[1]), int(match[2] or match[1])
        if b < a or b > 24:
            raise Problem("Zkontrolujte rozsah hodin.")
        result.update(range(a, b + 1))
    return result


def day_records(api, day, pupils):
    # 0.15.0's public get_lesson_attendance downloads this same account page
    # for every pupil. Read only the teacher's own payload, once per date.
    own = api.get_user_id().removeprefix("Ucitel")
    try:
        data = Attendance(api)._Attendance__get_attendance_data(own)
        students = data["students"]
        if not isinstance(students, dict):
            raise ValueError()
    except (MissingDataException, KeyError, ValueError, TypeError, AttributeError):
        raise InvalidPlan("Účet neposkytl čitelnou docházku. Zadejte účast ručně.") from None
    result = {}
    for group in pupils.values():
        for key in group:
            dates = students.get(key)
            if not isinstance(dates, dict):
                continue
            entries = dates.get(day.isoformat(), {})
            if isinstance(entries, list):
                entries = {str(i): row for i, row in enumerate(entries)}
            if not isinstance(entries, dict):
                continue
            # Keep just the period and presence flag, never notes or excuses.
            result[key] = {p: row.get("presence") for p, row in entries.items()
                           if isinstance(row, dict) and "presence" in row
                           and (p == "ad" or not p.startswith("a"))}
    return result


def describe(entries, hours):
    labels = {"A": "chybí", "P": "přítomen", "L": "pozdě", "E": "odešel"}
    unsupported = any(p != "ad" and not p.isdigit() for p in entries)
    codes = []
    for hour in sorted(hours):
        code = entries.get(str(hour), entries.get("ad"))
        if "ad" in entries and entries["ad"] != code:
            code = "?"
        codes.append(code if isinstance(code, str) and code in labels else "?")
    state = "review"
    if not unsupported and len(set(codes)) == 1:
        state = {"A": "absent", "P": "present"}.get(codes[0], "review")
    details = ", ".join(f"{h}. {labels.get(code, '?')}" for h, code in zip(sorted(hours), codes))
    if unsupported:
        details = "Časový záznam k ověření. " + details
    return state, details


class Session:
    def __init__(self, api):
        self.api = api
        self.factor = None
        self.rows = []
        self.days = {}
        self.pupils = defaultdict(dict)
        self.attendance_cache = None

    def handle(self, request):
        action = request["action"]
        if action == "login" and not self.rows and not self.factor:
            self.year = request["year"]
            self.school = school_id(request["school"])
            self.factor = self.api.login(request["user"], request["password"], self.school)
            if self.factor:
                return {"state": "factor"}
        elif action == "verify" and self.factor:
            if request["code"]:
                self.factor.finish_with_code(request["code"])
            elif self.factor.is_confirmed():
                self.factor.finish()
            else:
                return {"state": "factor"}
            self.factor = None
        elif action == "plan" and self.rows:
            return self.plan(request)
        elif action == "attendance" and self.rows:
            return self.attendance(request)
        else:
            raise Problem("Přihlaste se znovu.")
        if self.api.subdomain != self.school or not str(self.api.get_user_id()).startswith("Ucitel"):
            raise Problem("Vyžaduje se učitelský účet z vybrané školy.")
        if int(self.api.get_school_year()) != self.year:
            raise Problem("Školní rok v EduPage nesouhlasí s vybraným rokem.")
        self.rows = roster(self.api, self.pupils)
        return {"state": "ready", "rows": self.rows}

    def selection(self, request):
        try:
            day = datetime.strptime(request["date"], "%d.%m.%Y").date()
        except ValueError:
            raise InvalidPlan("Zkontrolujte datum akce.") from None
        if day.year - int(day.month < 9) != self.year:
            raise InvalidPlan("Datum je mimo připojený školní rok.")
        try:
            selected = periods(request["periods"])
        except Problem as exc:
            raise InvalidPlan(str(exc)) from None
        return day, selected

    def attendance(self, request):
        day, hours = self.selection(request)
        group = next((r for r in self.rows if r["name"].casefold() == request["class"].casefold()), None)
        if not group or group["total"] != request["total"]:
            raise InvalidPlan("Nesouhlasí třída nebo počet žáků. Ověřte seznam v EduPage.")
        members = self.pupils[group["id"]]
        now = time.monotonic()
        cache = self.attendance_cache
        if request.get("refresh") or not cache or cache[0] != day or now - cache[1] >= 300:
            self.attendance_cache = None
            cache = (day, now, day_records(self.api, day, self.pupils))
            self.attendance_cache = cache
        records = cache[2]
        wanted = {"ad", *map(str, hours)}
        if not any(any(p in wanted or not p.isdigit()
                       for p in records.get(key, {})) for key in members):
            raise InvalidPlan("Pro tuto třídu a hodiny nejsou záznamy dostupné. Zadejte účast ručně.")
        children = []
        seen = set()
        for key, name in members.items():
            if not name or name.casefold() in seen:
                raise InvalidPlan("EduPage nerozlišuje jména všech žáků. Zadejte počet ručně.")
            seen.add(name.casefold())
            state, details = describe(records.get(key, {}), hours)
            children.append(dict(name=name, state=state, details=details))
        children.sort(key=lambda c: (["absent", "review", "present"].index(c["state"]), c["name"]))
        return {"state": "attendance", "children": children}

    def plan(self, request):
        day, selected = self.selection(request)
        now = time.monotonic()
        if day not in self.days or now - self.days[day][0] >= 900:
            table = self.api.get_my_timetable(day)
            if table is None:
                raise InvalidPlan("Rozvrh není dostupný.")
            self.days[day] = (now, [(l.period, c.class_id) for l in table.lessons
                                    if not l.is_cancelled for c in l.classes or []])
        ids = {cid for hour, cid in self.days[day][1] if hour in selected}
        return {"state": "plan", "rows": [r for r in self.rows if r["id"] in ids]}


def main():
    api = Edupage(request_timeout=12)
    restrict(api.session)
    session = Session(api)
    try:
        for line in sys.stdin.buffer:
            try:
                request = json.loads(line)
                if request["action"] == "logout":
                    break
                with contextlib.redirect_stdout(sys.stderr):
                    result = session.handle(request)
                del line, request
            except ExpiredSession as exc:
                result = {"state": "expired", "message": str(exc)}
            except InvalidPlan as exc:
                result = {"state": "invalid", "message": str(exc)}
            except Problem as exc:
                result = {"state": "error", "message": str(exc)}
            except RequestException:
                result = {"state": "error", "message": "Připojení k EduPage selhalo."}
            except Exception:
                result = {"state": "error", "message": "Zkontrolujte přihlášení, ověření a oprávnění účtu."}
            print(json.dumps(result), flush=True)
            if result["state"] in ("error", "expired"):
                break
            del result
    finally:
        with contextlib.suppress(Exception):
            api.logout()
        api.session.close()


if __name__ == "__main__":
    main()
