import assert from "node:assert/strict";
const version=(await Bun.file("Cargo.toml").text()).match(/^version = "([0-9.]+)"/m)![1];
let d="target/negativni-"+crypto.randomUUID()+"/", f="ZZU-"+version+"-instalace-x64.exe",m="ZZU-aktualizace.bin";
const check=(dir:string,ver:string)=>Bun.spawnSync([process.execPath,"tools/overit.ts",ver,dir]).exitCode;
const read=async(n:string)=>new Uint8Array(await Bun.file("target/vydani/"+n).arrayBuffer())
let exe=await read(f),manifest=await read(m)
assert.equal(check("target/vydani",version),0)
await Bun.write(d+f,exe)
await Bun.write(d+m,manifest)
assert.equal(check(d,version),0)
exe[5000]^=1
await Bun.write(d+f,exe)
assert.equal(check(d,version),1)
await Bun.write(d+f,await read(f))
manifest[manifest.length-1]^=1
await Bun.write(d+m,manifest)
assert.equal(check(d,version),1)
await Bun.write(d+m,await read(m))
await Bun.write(d+"ZZU-0.0.0-instalace-x64.exe",await read(f))
assert.equal(check(d,"0.0.0"),1)
console.log("Správný soubor přijat, změněné EXE, podpis a jiné číslo verze odmítnuty.")
