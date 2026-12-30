# ŽZU – Žákovské zaznamenávání účasti

Verze 0.8 pro Windows x64. Spusťte **ŽZU.exe**. Program nevyžaduje účet, síť ani instalaci Excelu pro vytvoření výkazu.

## Jak začít

Na přehledu vyberte **Přidat třídu** pro ruční nastavení nebo **Z EduPage** pro import. Po nastavení tříd nabízí přehled **Zapsat akci**. Jestliže během zápisu přejdete na jinou stránku, k rozpracovanému formuláři se vrátíte přes **Pokračovat v zápisu**. Před zavřením programu akci uložte.

## Stránky aplikace

- **Přehled** ukazuje počet akcí, váženou účast a počet tříd se splněným cílem. Zobrazí až pět tříd s nejnižším plněním a pět naposledy uložených nových akcí.

- **Akce** slouží k zápisu. Přepnutí stránky zachová rozpracovanou akci do zavření aplikace nebo změny školního roku.

- **Třídy** obsahují všechny třídy a jejich roční cíle.

- **Výkazy** obsahují historii, úpravy akcí a oba exporty do Excelu.

- **EduPage** umožňuje zkontrolovat počty žáků před importem. Funkce je experimentální. Přístup reálného učitelského účtu ještě nebyl ověřen.

## Automatický školní rok

Při spuštění i po přechodu na 1. září sleduje aplikace datum Windows. Při ručním výběru jiného roku nebo při rozpracované akci či změně třídy zůstane výběr zachován. Automatický režim znovu zapnete výběrem aktuálního roku. Nový rok má vlastní třídy a cíle.

## EduPage

1. Nechte soubory ŽZU.exe a zzu-edupage.exe ve stejné složce. Pomocný program se spustí až po stisku **Načíst třídy**. Python je součástí tohoto programu.

2. V aktuálním roce otevřete **EduPage**. Zadejte část adresy školy před .edupage.org a učitelské přihlášení. Volba **Zapamatovat přihlášení** je výchozím nastavením vypnutá. Zapněte ji jen ve vlastním profilu Windows. Po úspěšném ověření se škola, jméno a heslo uloží do Správce pověření Windows na tomto počítači. Ověřovací kód se neukládá. Při výzvě potvrďte přístup v telefonu a klikněte na **Ověřit přihlášení**, případně zadejte obdržený kód.

3. Porovnejte počty se školní evidencí. Oprávnění mohou omezit seznam žáků. Třídy bez dostupného počtu se nezobrazí. Párování používá zkratku třídy a rok. Ověřte školu, protože místní úložiště je společné pro jeden profil Windows.

4. Volitelně vyplňte datum a hodiny v **Akce** a v **EduPage** použijte **Označit podle rozvrhu**. Vyberou se návrhy z rozvrhu učitele. Rozvrh sám o sobě nepotvrzuje účast na akci.

5. Zkontrolujte výběr a potvrďte **Uložit vybrané třídy**. U stejných názvů se aktualizuje počet žáků. Nové třídy začínají s cílem 5 akcí. Tlačítko **Zpět na akci** může předvolit první vybranou uloženou třídu. Účast můžete zadat ručně nebo ověřit podle postupu níže.

6. Po 15 minutách bez dotazu relace vyprší. S uloženým účtem se ŽZU při dalším požadavku na rozvrh nebo docházku pokusí obnovit přihlášení jednou. EduPage může znovu požádat o ověření. Při spuštění se aplikace ke škole nepřipojuje.

7. **Odpojit** ukončí relaci, vymaže náhled a pozastaví automatické připojení do ručního připojení nebo restartu ŽZU. **Zapomenout účet** také odstraní uložené přihlášení. Při změně hesla nejprve zapomeňte účet a poté zadejte nové údaje.

## Kontrola docházky v EduPage

1. Po přihlášení vyberte v části **Akce** uloženou třídu, datum a hodiny (např. 2–4 nebo 2, 4). Klikněte na **Docházka z EduPage**.

2. Porovnejte záznamy po hodinách s účastí na akci. Návrh **Chybí** nebo **Přítomen** vznikne jen při jednoznačném shodném záznamu za všechny zadané hodiny nebo za celý den. Pozdní příchod, dřívější odchod, rozpor nebo neúplná data vyžadují rozhodnutí. Otazník označuje neznámý údaj.

3. Vyberte žáka a upravte účast tlačítkem **Přítomen** nebo **Chybí**. Po vyřešení všech řádků stiskněte **Potvrdit účast třídy**. Tím do rozpracované akce přenesete počet přítomných. Opakujte pro další třídy a stiskněte **Uložit akci**. Změna data nebo hodin vyžaduje novou kontrolu nebo ruční potvrzení počtu.

4. **Zrušit** zavře náhled bez změny akce. **Načíst znovu** obnoví podklady ze školy. Ve stejném náhledu zachová ruční volby u nezměněných záznamů. Změny označí a vyžádá nové rozhodnutí. Po zavření náhledu lze porovnat pouze počty. Změny se zapíšou až po potvrzení a uložení akce. Náhled nepíše do EduPage. ŽZU do historie ani Excelu neukládá jména, omluvenky nebo důvody absence.

Doplněk využívá pouze data dostupná přihlášenému účtu. V paměti drží seznam žáků po dobu relace a záznamy jednoho dne. Pro další dotazy je použije nejvýše pět minut od načtení. Odpojení ukončí relaci a vymaže náhled. Na některých školách nemusí učitelský účet zpřístupnit žákovskou docházku přes toto neoficiální rozhraní. Při nedostupných datech, nejednoznačných jménech nebo rozdílném počtu žáků zadejte účast ručně. Přístup reálné školy zatím nebyl ověřen.

## První akce

1. Vyberte školní rok. Začíná 1. září a končí 31. srpna.

2. Na stránce **Třídy** zadejte název třídy, počet žáků a roční cíl. Klikněte na **Uložit třídu**. Při stejném názvu ve stejném roce se upraví počty, při jiném názvu vznikne další třída.

3. Na stránce **Akce** vyplňte název a datum akce. Volitelně připište vyučovací hodiny, třeba 2–4.

4. V nabídce **Třída** vyberte třídu, zadejte počet přítomných a klikněte na **Přidat třídu**. Pro opravu vyberte řádek, upravte počet a zvolte **Změnit počet**. Opakujte pro další třídy. Výsledek se počítá ze součtu žáků.

5. Klikněte na **Uložit akci**. Každé zapojené třídě se započítá jedna akce. Pro opravu zvolte záznam na stránce **Výkazy** a klikněte na **Upravit akci**. Úprava nahradí původní záznam.

6. Na stránce **Výkazy** nastavte záhlaví a styl a vyberte výkaz pro akci nebo celý rok. Po úspěšném exportu se nastavení uloží. Roční součet počítá účasti, stejný žák se může započítat na více akcích.

## Data

Soubory JSON jsou v `%LOCALAPPDATA%\ZZU` v profilu Windows. Pro ruční zálohu po zavření aplikace zkopírujte celou složku na zabezpečené místo. Staré akce si pamatují původní počty žáků. Změnu počtu v rozpracované akci promítnete odebráním a opětovným přidáním třídy. Verze 0.8 nemá automatické zálohy, síťovou synchronizaci ani instalátor.

## Vývoj

Rust 1.90, Windows x64, Win32. Příkazy pro místní sestavení s dostupným GNU toolchainem a staženými závislostmi v PowerShellu.

```powershell
$env:RUSTUP_TOOLCHAIN="1.90.0-x86_64-pc-windows-gnu"
$env:Path="$HOME/.cargo/bin;$HOME/.rustup/toolchains/$env:RUSTUP_TOOLCHAIN/lib/rustlib/x86_64-pc-windows-gnu/bin/self-contained;$env:Path"
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
cargo build --locked --offline --release
Copy-Item target/release/zzu.exe target/release/ŽZU.exe -Force
```

Výsledkem je `target/release/ŽZU.exe`. Pro EduPage přiložte odpovídající `zzu-edupage.exe`.

## Sestavení doplňku

Zdroj adaptéru je v bridge/edupage_bridge.py. Využívá neoficiální [edupage-api 0.15.0](https://github.com/EdupageAPI/edupage-api) pod licencí GPL-3.0-or-later.

```powershell
uv venv target/edu-env --python 3.13
uv pip install --python target/edu-env/Scripts/python.exe edupage-api==0.15.0 pyinstaller==6.22.3
target/edu-env/Scripts/python.exe -m unittest discover -s bridge
target/edu-env/Scripts/pyinstaller.exe --clean --noconfirm --onefile --console --name zzu-edupage --specpath target --workpath target/edu-build --distpath target/release --log-level WARN bridge/edupage_bridge.py
(Get-FileHash target/release/zzu-edupage.exe).Hash | Set-Content -Encoding ascii bridge/adapter.sha256
cargo build --release --locked
Copy-Item target/release/zzu.exe target/release/ŽZU.exe -Force
```

## Návrh distribuce

Pro pilotní provoz doporučuji podepsaný MSIX a soubor .appinstaller na školním HTTPS serveru. Windows při spuštění zkontroluje aktualizaci nejvýše jednou za 24 hodin. Volby OnLaunch, HoursBetweenUpdateChecks=24, ShowPrompt=true a UpdateBlocksActivation=false umožní aktualizaci odložit. V offline škole správce předá stejný podepsaný MSIX místně. Před nasazením ověřit zásady školy, důvěryhodnost podpisu a dostupnost App Installeru.

Před přechodem z přenosné verze otestovat import původní složky dat do profilu balíčku, zálohu před migrací, upgrade se zachováním akcí a start bez internetu. Zachovat identitu balíčku a vydavatele. Kontrolní scénář zahrne odmítnutí balíčku s chybným podpisem a obnovu ze zálohy. Zatím se nic nepublikuje.

[Microsoft – nastavení aktualizací](https://learn.microsoft.com/en-us/windows/msix/app-installer/update-settings) · [Microsoft – podepisování balíčků](https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview)

