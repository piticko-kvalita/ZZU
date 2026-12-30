import json
import unittest
from types import SimpleNamespace as Record
from unittest.mock import Mock, patch
from edupage_bridge import Session, ExpiredSession, Problem, school_id, restrict


class OfflineTests(unittest.TestCase):
    def test_expired_session(self):
        for status, path in [(401, "/dashboard/"), (200, "/login/")]:
            session = Mock()
            session.send.return_value = Record(status_code=status, url="https://demo.edupage.org" + path)
            restrict(session)
            with self.assertRaises(ExpiredSession):
                session.send(Record(url="https://demo.edupage.org/dashboard/"))

    def setUp(self):
        self.api = Mock()
        self.api.login.return_value = None
        self.api.subdomain = "skola"
        self.api.get_school_year.return_value = 2026
        self.api.get_user_id.return_value = "Ucitel1"
        self.api.get_classes.return_value = [
            Record(short="6.A", class_id=1), Record(short="6.B", class_id=2)]
        self.api.get_all_students.return_value = [
            Record(class_id=1, person_id=i, name_short="private") for i in [1,2,2]]
        self.session = Session(self.api)
        self.login = dict(action="login", school="skola.edupage.org", user="test",
                          password="dummy", year=2026)

    def test_bulk(self):
        result = self.session.handle(self.login)
        self.assertEqual(result["rows"], [dict(name="6.A", total=2, id=1)])
        self.assertNotIn("private", json.dumps(result))
        self.api.get_all_students.assert_called_once()
        self.api.get_classes.assert_called_once()

    def test_factor(self):
        self.api.login.return_value = Mock()
        self.assertEqual(self.session.handle(self.login)["state"], "factor")
        self.api.get_all_students.assert_not_called()
        self.session.handle(dict(action="verify", code="123456"))
        self.api.login.return_value.finish_with_code.assert_called_once_with("123456")

    def test_safety(self):
        with self.assertRaises(Problem):
            school_id("other.net/a")
        mock = Mock()
        restrict(mock)
        with self.assertRaises(Problem):
            mock.send(Record(url="https://edupage.org.example.com/"))
        self.api.get_school_year.return_value = 2025
        with self.assertRaises(Problem):
            self.session.handle(self.login)
        self.api.get_all_students.assert_not_called()

    @patch("edupage_bridge.time.monotonic", side_effect=[100, 110, 1010])
    def test_plan(self, clock):
        self.session.handle(self.login)
        self.api.get_my_timetable.return_value = Record(lessons=[
            Record(period=i, is_cancelled=i==4, classes=[Record(class_id=1)]) for i in [2,4]])
        q = dict(action="plan", date="18.12.2026", periods="2–4")
        self.assertEqual(len(self.session.handle(q)["rows"]),1)
        q["periods"]="4"
        self.assertEqual(self.session.handle(q)["rows"],[])
        self.api.get_my_timetable.assert_called_once()
        self.session.handle(q)
        self.assertEqual(self.api.get_my_timetable.call_count,2)

    def prepare_records(self):
        for i, student in enumerate(self.api.get_all_students.return_value):
            student.name_short = ("Test A", "Test B", "Test B")[i]
        self.session.handle(self.login)
        self.api.session.get.return_value.text = (
            'ASC.requireAsync("/dashboard/dochadzka.js#initZiak").then(function(f){return f(gi1,gi2,'
            + json.dumps({"students": {
                "1":{"2026-12-18":{"2":{"presence":"A","note":"NEVER"},"3":{"presence":"A"},
                                    "4":{"presence":"P"}}},
                "2":{"2026-12-18":{"ad":{"presence":"P"}},"2026-12-17":{"ad":{"presence":"A"}}},
                "99":{"2026-12-18":{"ad":{"presence":"A"}}}}})
            + ',[1],true);});')
        return {"action":"attendance","class":"6.A","total":2,"date":"18.12.2026","periods":"2–3"}

    def test_scoped_attendance_and_cache(self):
        q = self.prepare_records()
        result = self.session.handle(q)
        self.assertEqual([(x["name"],x["state"]) for x in result["children"]],
                         [("Test A","absent"),("Test B","present")])
        self.assertNotIn("NEVER",json.dumps(result))
        q["periods"]="2, 4"
        self.assertEqual(self.session.handle(q)["children"][0]["state"],"review")
        self.api.session.get.assert_called_once()
        self.assertEqual(self.api.session.get.call_args.kwargs["params"]["ebuid"],"1")
        q["refresh"]=True
        self.session.handle(q)
        self.assertEqual(self.api.session.get.call_count,2)

    def test_missing_data_is_not_present(self):
        q = self.prepare_records()
        q["date"]="17.12.2026"
        result = self.session.handle(q)
        self.assertEqual([x["state"] for x in result["children"]],["absent","review"])
        q["date"]="16.12.2026"
        with self.assertRaises(Problem):
            self.session.handle(q)

    def test_ambiguity(self):
        from edupage_bridge import describe
        for data in [{"2":"L"},{"2":"E"},{"ad":"A","2":"P"},{"2":"A","h1":"P"},
                     {"2":""},{"2":"?"},{}]:
            self.assertEqual(describe(data,{2})[0],"review")
        self.assertEqual(describe({"ad":"A"},{2,3})[0],"absent")
        self.assertEqual(describe({"2":"A"},{2,3})[0],"review")

    def test_wrong_scope_and_missing_permission(self):
        q=self.prepare_records()
        for change in [{"total":1},{"class":"7.B"},{"date":"30.08.2026"},{"periods":"3-1"}]:
            with self.assertRaises(Problem):
                self.session.handle(q | change)
        self.api.session.get.assert_not_called()
        self.api.session.get.return_value.text="permission denied"
        with self.assertRaises(Problem):
            self.session.handle(q)
        self.api.session.get.assert_called_once()

