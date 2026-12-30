## ŽZU 0.9.2 · Kontrola aktualizací bez restartu

**[Stáhnout instalátor pro Windows x64](https://github.com/piticko-kvalita/ZZU/releases/download/v0.9.2/ZZU-0.9.2-instalace-x64.exe)** · [Český návod](https://github.com/piticko-kvalita/ZZU/blob/v0.9.2/README.md#automatické-aktualizace)

**Máte ŽZU 0.9.1?** Pokud máte zapnutou kontrolu, otevřete ŽZU, počkejte na přípravu nové verze a po uložení práce aplikaci zavřete. Instalaci vyřídí ŽZU.

**Používáte 0.9.0?** Zavřete ŽZU, zálohujte složku `%LOCALAPPDATA%\ZZU` a jednou spusťte instalátor 0.9.2 ve stejném účtu Windows. Starší verzi nemusíte odinstalovat. Po dokončení otevřete ŽZU z nabídky Start.

![Přehled školy se stavem aktualizací v levé části okna](https://raw.githubusercontent.com/piticko-kvalita/ZZU/v0.9.2/docs/prehled.png)

### Co je nového

- Po obnovení připojení klikněte na **Zkusit znovu**. Kontrolu můžete spustit i ručně tlačítkem **Zkontrolovat**.

- Při nedokončené aktualizaci ŽZU vysvětlí, že můžete dál pracovat. Pokud se pokusíte aplikaci znovu otevřít během instalace, vyzve vás, abyste chvíli počkali.

- Správce školy může [ověřit podpis a otisk prvního instalátoru](https://github.com/piticko-kvalita/ZZU/blob/v0.9.2/README.md#ověření-před-první-instalací-pro-správce) ještě před spuštěním.

### Jak získáte příští verzi

1. Při spuštění ŽZU vyhledá na GitHubu nové stabilní vydání. Mezitím můžete normálně zapisovat účast.

2. ŽZU ověří podpis údajů o vydání a kontrolní součet staženého instalátoru. Vlevo uvidíte, až bude nová verze připravená.

3. Uložte práci a zavřete aplikaci. Instalace proběhne automaticky bez dalšího průvodce. Před opětovným spuštěním ŽZU chvíli počkejte.

Bez připojení můžete dál pracovat. Kontrola se zopakuje při příštím spuštění. Pro školy s centrální správou je k dispozici volba **Vypnout kontrolu**.

### Soubory ke stažení

Pro instalaci potřebujete pouze **ZZU-0.9.2-instalace-x64.exe**. Soubor **ZZU-aktualizace.bin** používá aplikace k ověření vydání. **SHA256.txt** obsahuje otisk pro ruční kontrolu.

První instalátor nemá podpis Windows Authenticode. Podpis aktualizací ověřuje přímo ŽZU. Připojení k EduPage je nadále experimentální a nebylo ověřeno na skutečném školním účtu.

