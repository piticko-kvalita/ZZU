# ŽZU · Evidence účasti na školních akcích

Kolik žáků se zúčastnilo exkurze a kterým třídám ještě chybí akce do ročního cíle? V ŽZU zadáte počty za jednotlivé třídy a získáte přehled za celý školní rok. Ruční evidence funguje bez internetu a bez účtu. Pro vytvoření výkazu Excel nepotřebujete.

**[Stáhnout ŽZU 0.9.3 pro Windows x64](https://github.com/piticko-kvalita/ZZU/releases/download/v0.9.3/ZZU-0.9.3-instalace-x64.exe)** · [Poznámky k vydání](https://github.com/piticko-kvalita/ZZU/releases/tag/v0.9.3) · [První akce](#první-akce) · [Obnova dat](#obnova-dat)

![Přehled školního roku se dvěma třídami a jednou akcí](docs/prehled.png)

## Barevné motivy

V horní části okna vedle školního roku vyberte **Motiv**. Vzhled se změní okamžitě i při rozepsané akci. K původnímu modrému provedení se vrátíte volbou **Klasika**.

| Les | Levandule |
| --- | --- |
| ![Les se zelenou navigací](docs/les.png) | ![Levandule s fialovými prvky](docs/levandule.png) |
| **Půlnoc** | **Kontrast** |
| ![Půlnoc s tmavě modrým pozadím](docs/pulnoc.png) | ![Kontrast se žlutými prvky na černém pozadí](docs/kontrast.png) |

Volba se ukládá do souboru `motiv.txt` ve složce dat vašeho profilu Windows. Styl výkazů pro Excel se nastavuje zvlášť v části **Výkazy**. Barvy systémových dialogů a instalátoru určuje Windows.

## Instalace

1. Zavřete starší verzi ŽZU. Při aktualizaci si nejprve zkopírujte složku `%LOCALAPPDATA%\ZZU` na bezpečné místo.

2. Před spuštěním může správce [ověřit původ a obsah instalátoru](#ověření-před-první-instalací-pro-správce). Spusťte stažený soubor **ZZU-0.9.3-instalace-x64.exe**. Instalátor je v češtině a instaluje aplikaci do vašeho profilu. Soubor není digitálně podepsaný. Na školním počítači dodržujte pravidla správce.

3. Otevřete **ŽZU** z nabídky Start. Přenosná verze 0.8 používá ve stejném profilu stejnou složku dat. Při odinstalování zůstávají záznamy v počítači. Pokud jste si uložili přihlášení, před odinstalováním můžete v EduPage zvolit **Zapomenout účet**.

## Automatické aktualizace

**Máte 0.9.1 nebo 0.9.2?** Pokud je kontrola zapnutá, stačí otevřít aplikaci, počkat na oznámení o nové verzi, uložit práci a ŽZU zavřít. Při dalším spuštění uvidíte vlevo číslo nové verze.

**Z verze 0.9.0 přejděte jednou ručně.** Zavřete ji a spusťte instalátor 0.9.3 ve stejném účtu Windows. Předchozí verzi nemusíte odinstalovat.

Při spuštění nainstalované aplikace ŽZU na pozadí zkontroluje nejnovější stabilní vydání na GitHubu. Stav a číslo verze najdete vlevo pod navigací. Kontrola neposílá údaje tříd ani přihlášení k EduPage. „Místní režim“ znamená, že ŽZU není připojené k EduPage.

| Stav | Co bude dál |
| --- | --- |
| Máte aktuální verzi | Žádná akce není potřeba. |
| Verze je připravena | Dokončete zápis a zavřete ŽZU. Instalace proběhne bez průvodce. Před novým spuštěním chvíli počkejte. |
| Kontrola se nezdařila | Můžete dál pracovat bez sítě. Po obnovení připojení klikněte na **Zkusit znovu** nebo počkejte na příští spuštění. |
| Aktualizace se nezdařila | Můžete dál pracovat. Po obnovení připojení klikněte na **Zkusit znovu**. Při opakovaném selhání kontaktujte správce školy. |
| Ověření selhalo | ŽZU odmítlo aktualizaci. Zůstává stávající verze. |

Od verze 0.9.2 můžete použít **Zkontrolovat**, když je kontrola zapnutá, právě neběží a není připravená instalace. Při chybě se tlačítko změní na **Zkusit znovu**. Pokud ověření opakovaně selže, pokračujte ve stávající verzi a obraťte se na správce školy.

[Ukázka po chybě](docs/chyba.png) · [Ukázka připravené instalace](docs/pripraveno.png) (číslo 1.2.3 je pouze příklad).

Po stažení se ověří podpis údajů o vydání a otisk SHA-256 instalátoru. Při zavření před dokončením stahování se pokus odloží na další spuštění. Pokud zavření zrušíte, ŽZU zůstane otevřené a instalace počká.

Ve školách s centrální správou zvolte **Vypnout kontrolu**. Tím zrušíte také případnou připravenou instalaci. Volba zůstane uložená v profilu Windows. Tlačítko **Zapnout kontrolu** spustí nové vyhledávání. Přenosná kopie bez instalačního souboru `zzu-instalace.txt` aktualizace nespouští.

### Obnova po přerušení instalace

Pokud se instalace přerušila například vypnutím počítače a ŽZU nejde otevřít, ponechte data ve složce `%LOCALAPPDATA%\ZZU`. Po ukončení ŽZU si tuto složku nejprve zkopírujte na bezpečné místo. Stáhněte [aktuální instalátor](https://github.com/piticko-kvalita/ZZU/releases/latest) a spusťte ho znovu ve stejném účtu Windows do původní složky programu. Není třeba mazat data ani předem odinstalovat ŽZU.

Po dokončení otevřete ŽZU z nabídky Start. Zkontrolujte číslo verze, vybraný školní rok a poslední záznam ve Výkazech. Pokud se aplikace stále neotevře, obraťte se na správce školy.

## Ověření před první instalací pro správce

Instalátor nemá podpis Windows Authenticode. Pokud už máte důvěryhodnou kopii zdrojového kódu s veřejným klíčem ŽZU, můžete instalační soubor ověřit bez jeho spuštění. Do jedné složky uložte instalátor a soubor **ZZU-aktualizace.bin** stejného vydání. V kořeni důvěryhodné kopie projektu spusťte pomocí Bun příkaz `bun tools/overit.ts 0.9.3 cesta-ke-složce`.

Nástroj kontroluje podpis, verzi a otisk instalátoru. Při chybě instalaci zastavte. Ověřovací nástroj a klíč získané pouze ze stejného neověřeného zdroje jako instalátor samy nepotvrzují původ první instalace.

## Ukázka jedné akce

Na akci *Prevence & bezpečí* přišlo 25 z 28 žáků 6.A a 24 z 26 žáků 6.B. Celkem je to **49 z 54 žáků (90,7 %)**. ŽZU sčítá žáky obou tříd, takže větší třída má při výpočtu odpovídající váhu.

![Úprava akce a účast jednotlivých tříd](docs/akce.png)

| [Nastavení tříd](docs/tridy.png) | [Historie a export](docs/vykazy.png) |
| --- | --- |
| ![Třídy a jejich cíle](docs/tridy.png) | ![Výkazy pro jednu akci a celý rok](docs/vykazy.png) |
| Třída 6.A má dnes 31 žáků. Uložená akce dál počítá s tehdejšími 28. | Vyberte akci pro opravu nebo uložte výkaz ve formátu XLSX. |

Všechny snímky používají smyšlené údaje. [Takto vypadá první spuštění.](docs/zacatek.png)

## Jak začít

Na přehledu vyberte **Přidat třídu** pro ruční nastavení nebo **Z EduPage** pro import. Po nastavení tříd nabízí přehled **Zapsat akci**. Jestliže během zápisu přejdete na jinou stránku, k rozpracovanému formuláři se vrátíte přes **Pokračovat v zápisu**. Před zavřením programu akci uložte.

## Stránky aplikace

- **Přehled** ukazuje počet akcí, váženou účast a počet tříd se splněným cílem. Zobrazí až pět tříd s nejnižším plněním a pět naposledy uložených nových akcí.

- **Akce** slouží k zápisu. Přepnutí stránky zachová rozpracovanou akci do zavření aplikace nebo změny školního roku.

- **Třídy** obsahují všechny třídy a jejich roční cíle.

- **Výkazy** obsahují historii, úpravy akcí a oba exporty do Excelu.

- **EduPage** umožňuje zkontrolovat počty žáků před importem. Funkce je experimentální. Přístup reálného učitelského účtu ještě nebyl ověřen.

## První akce

1. Vyberte školní rok. Začíná 1. září a končí 31. srpna.

2. Na stránce **Třídy** zadejte název třídy, počet žáků a roční cíl. Klikněte na **Uložit třídu**. Při stejném názvu ve stejném roce se upraví počty, při jiném názvu vznikne další třída.

3. Na stránce **Akce** vyplňte název a datum akce. Volitelně připište vyučovací hodiny, třeba 2–4.

4. V nabídce **Třída** vyberte třídu, zadejte počet přítomných a klikněte na **Přidat třídu**. Pro opravu vyberte řádek, upravte počet a zvolte **Změnit počet**. Opakujte pro další třídy. Výsledek se počítá ze součtu žáků.

5. Klikněte na **Uložit akci**. Každé zapojené třídě se započítá jedna akce. Pro opravu zvolte záznam na stránce **Výkazy** a klikněte na **Upravit akci**. Úprava nahradí původní záznam.

6. Na stránce **Výkazy** nastavte záhlaví a styl a vyberte výkaz pro akci nebo celý rok. Po úspěšném exportu se nastavení uloží. Roční součet počítá účasti, stejný žák se může započítat na více akcích.

## Obnova dat

Po ukončení ŽZU otevřete pomocí **Win + R** složku `%LOCALAPPDATA%\ZZU`. Před každým přepsáním existujícího souboru ŽZU vytvoří jednu kopii předchozí verze s příponou `.bak`. Při prvním uložení záloha ještě neexistuje. Každý soubor má vlastní zálohu na stejném disku. Pro ochranu před poruchou disku pravidelně kopírujte celou složku na jiné zabezpečené úložiště.

1. Nechte aplikaci zavřenou a zkopírujte nejprve celou složku jinam. V Průzkumníku zapněte zobrazení přípon souborů.

2. Pro návrat o jedno uložení zkopírujte například **events-v1.json.bak** z uložené kopie do pracovní složky pod názvem **events-v1.json**. Tím nahradíte aktuální historii akcí. Pro třídy zkopírujte **classes-v1.json.bak** jako **classes-v1.json** a pro nastavení výkazů **report-v1.json.bak** jako **report-v1.json**.

3. Spusťte ŽZU a ověřte školní rok a poslední akci. Pokud soubor zálohy chybí, použijte vlastní dřívější kopii.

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

## Sestavení instalátoru

Po sestavení doplňku a hlavní aplikace zkopírujte nový soubor `target/release/zzu-edupage.exe` do kořene projektu. Jeho otisk SHA-256 musí odpovídat souboru `bridge/adapter.sha256` použitému při překladu ŽZU. V Inno Setup 6.7 s českým překladem zkompilujte `instalace.iss`. Instalátor vznikne ve složce `target/vydani`. Obsahuje i zdrojový kód adaptéru a knihovny edupage-api a texty licencí závislostí.

Pro test doplňku zkopírujte jeho EXE také do `target/debug/deps` a spusťte `cargo test --locked packaged_adapter_offline -- --ignored`. Proměnná prostředí `ZZU_PREVIEW=1` navíc uloží do složky target snímky testovacích oken.

## Vydání další verze

1. Sjednoťte číslo verze v Cargo a v instalačním skriptu. Sestavte a otestujte aplikaci i instalátor.

2. V původním podpisovém profilu Windows spusťte `cargo run --locked --example podpis`. Nástroj porovná verzi instalátoru s verzí projektu a ověří shodu veřejného klíče. Soukromý klíč zůstává v úložišti Windows. Ztráta přístupu ke klíči vyžaduje ruční přechod na nové vydání s novým veřejným klíčem.

3. Spusťte `cargo test --locked signed_release -- --ignored`. Do stabilního vydání se značkou `vX.Y.Z` přiložte odpovídající `ZZU-X.Y.Z-instalace-x64.exe`, `ZZU-aktualizace.bin` a `SHA256.txt` ze složky `target/vydani`. Po zveřejnění ověřte stažení pomocí `cargo test --locked published -- --ignored`.
