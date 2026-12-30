// Ověření před instalací. Nikdy nespouští stažený program.
import { join } from "node:path";

const pin = "efac284f793ed9dfec9c59152534b6775cb19c892754c06da6518095db409ecf";
const sha = (data: Uint8Array) => new Bun.CryptoHasher("sha256").update(data).digest("hex");
async function read(path: string, limit: number) {
  const file = Bun.file(path);
  if (!file.size || file.size > limit) throw Error();
  return new Uint8Array(await file.arrayBuffer());
}
async function verify() {
  const [version, dir] = Bun.argv.slice(2);
  if (!dir || !/^\d+\.\d+\.\d+$/.test(version)) throw Error();
  const pub = await read(join(import.meta.dir, "../src/aktualizace.pub"), 72);
  if (sha(pub) !== pin) throw Error();
  const key = await crypto.subtle.importKey("raw",
    new Uint8Array([4, ...pub.subarray(8)]),
    {name: "ECDSA", namedCurve: "P-256"}, false, ["verify"]);
  const feed = await read(join(dir, "ZZU-aktualizace.bin"), 256);
  const payload = feed.slice(0, -64);
  if (!await crypto.subtle.verify({name:"ECDSA", hash:"SHA-256"}, key, feed.slice(-64), payload)) throw Error();
  const exe = await read(join(dir, `ZZU-${version}-instalace-x64.exe`), 96 * 1024 * 1024);
  const expected = new TextEncoder().encode(`ZZU-x64-v1\n${version}\n${sha(exe)}\n`);
  if (!Buffer.from(expected).equals(Buffer.from(payload))) throw Error();
  console.log(`Podpis a otisk instalátoru ŽZU ${version} souhlasí.`);
}
verify().catch(() => {
  console.error("Ověření selhalo. Instalátor nespouštějte. Zkontrolujte verzi a oba soubory.");
  process.exitCode = 1;
});

