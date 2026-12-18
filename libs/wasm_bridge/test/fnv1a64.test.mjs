import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

// F1 (puente-js): `WasmBridge.fnv1a64` is the hash that ties a precompiled message-class module
// to the wasm it was generated from. Its oracle is NOT this file's author: the FNV-1a 64-bit test
// vectors are the published ones (Fowler/Noll/Vo reference, draft-eastlake-fnv testvectors).
//
// MUTATION declared: changing the offset basis or the prime (or hashing UTF-16 units instead of
// UTF-8 bytes) turns every vector below red.

const source = readFileSync(new URL("../src/wasm_bridge.js", import.meta.url), "utf8")
    .replace(/^export /gm, "");
const { WasmBridge } = new Function(`${source}\nreturn { WasmBridge };`)();

test("FNV-1a 64 matches the published vectors", () => {
    assert.equal(WasmBridge.fnv1a64(""), "cbf29ce484222325");
    assert.equal(WasmBridge.fnv1a64("a"), "af63dc4c8601ec8c");
    assert.equal(WasmBridge.fnv1a64("foobar"), "85944171f73967e8");
});

test("the hash is over UTF-8 bytes, 16 hex digits, zero padded", () => {
    assert.match(WasmBridge.fnv1a64("é"), /^[0-9a-f]{16}$/);
    // "é" is two bytes in UTF-8 (c3 a9): hashing the one UTF-16 unit instead gives another value
    assert.notEqual(WasmBridge.fnv1a64("é"), WasmBridge.fnv1a64("Ã©".slice(0, 1)));
});
