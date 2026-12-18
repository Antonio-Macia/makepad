import { assert, read_text, test } from "makepad-web-test";

// The dispatcher of `Cx::app_js_call` (FromWasmAppJsCall in web.js): the closed module grammar,
// exactly one answer per request id, and answers always delivered from a microtask (never inside
// the pump that is dispatching the call). Modules are real ES modules the page can import.
//
// MUTATIONS declared (each run by hand, each turns a test red): the regex accepting `..`
// -> "an invalid module path is answered with status 4"; `answered` never set -> "a function that
// answers twice still gets one answer"; `queueMicrotask(` removed from `send` -> "the answer is
// never delivered inside the call that asked".

const web_window = {
  devicePixelRatio: 1,
  innerWidth: 800,
  innerHeight: 600,
  navigator: { userAgent: "test", platform: "test" },
  addEventListener() {},
};
class MockWasmBridge {
  static is_phone() {
    return false;
  }
}
const source = read_text(new URL("./web.js", import.meta.url))
  .replace(/^import .*\n/gm, "")
  .replace(/^export /gm, "");
const load = new Function(
  "WasmBridge",
  "window",
  "document",
  "navigator",
  "screen",
  "performance",
  "console",
  `${source}\nreturn { WasmWebBrowser };`,
);
const { WasmWebBrowser } = load(
  MockWasmBridge,
  web_window,
  {},
  web_window.navigator,
  { width: 0, height: 0 },
  { now: () => 0 },
  { log() {}, warn() {}, error() {} },
);

function browser() {
  const b = Object.create(WasmWebBrowser.prototype);
  b.webgl_context_lost = false;
  b.answers = [];
  b.in_call = false;
  b.clone_data_u8 = () => new Uint8Array([1, 2, 3]);
  b.free_data_u8 = () => {};
  b.to_wasm = { ToWasmAppJsResult: (args) => b.answers.push({ ...args, delivered_inside_call: b.in_call }) };
  b.do_wasm_pump = () => {};
  return b;
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 20));
const call = (b, module, fn) => {
  b.in_call = true;
  b.FromWasmAppJsCall({ request_id_lo: 7, request_id_hi: 0, module, function: fn, text: "hi", data: {} });
  b.in_call = false;
};
test("an invalid module path is answered with status 4", async () => {
  for (const bad of ["../x.js", "app_js/../x.js", "web_worker.js", "data:text/javascript,1", "app_js/x.mjs", "http://evil/app_js/x.js", "app_js/UP.js"]) {
    const b = browser();
    call(b, bad, "f");
    await settle();
    assert.equal(b.answers.length, 1, bad);
    assert.equal(b.answers[0].status, 4, bad);
  }
});

test("a module that does not load is answered with status 2", async () => {
  const b = browser();
  call(b, "app_js/does_not_exist_zz.js", "f");
  await settle();
  assert.equal(b.answers.length, 1);
  assert.equal(b.answers[0].status, 2);
});

test("the answer is never delivered inside the call that asked", async () => {
  const b = browser();
  b.app_js_modules = new Map([["app_js/m.js", { f: () => ({ text: "ok" }) }]]);
  call(b, "app_js/m.js", "f");
  assert.equal(b.answers.length, 0, "nothing is delivered synchronously");
  await settle();
  assert.equal(b.answers.length, 1);
  assert.equal(b.answers[0].status, 0);
  assert.equal(b.answers[0].text, "ok");
  assert.equal(b.answers[0].delivered_inside_call, false);
});

test("a function that answers twice still gets one answer", async () => {
  const b = browser();
  // a thenable that resolves twice, then throws: three attempts to answer one request
  const twice = { then(resolve) { resolve({ text: "a" }); resolve({ text: "b" }); throw new Error("late"); } };
  b.app_js_modules = new Map([["app_js/m.js", { f: () => twice }]]);
  call(b, "app_js/m.js", "f");
  await settle();
  assert.equal(b.answers.length, 1, "one per request id");
  assert.equal(b.answers[0].text, "a");
});

test("only own function exports are called, and a bad answer is status 5", async () => {
  const b = browser();
  b.app_js_modules = new Map([["app_js/m.js", Object.assign(Object.create({ inherited() {} }), { bad: () => ({ text: 5 }), data_only: () => ({ data: new Uint8Array([9]) }), plain: 3 })]]);
  call(b, "app_js/m.js", "inherited");
  call(b, "app_js/m.js", "plain");
  call(b, "app_js/m.js", "bad");
  call(b, "app_js/m.js", "data_only");
  call(b, "app_js/m.js", "precargar");
  await settle();
  assert.deepEqual(b.answers.map((a) => a.status), [3, 3, 5, 0, 0]);
  assert.deepEqual(Array.from(b.answers[3].data), [9]);
});

test("a promise answer is delivered, a rejection is status 1, a lost context drops it", async () => {
  const b = browser();
  b.app_js_modules = new Map([["app_js/m.js", { ok: async () => ({ text: "late" }), no: async () => { throw new Error("x"); } }]]);
  call(b, "app_js/m.js", "ok");
  call(b, "app_js/m.js", "no");
  await settle();
  assert.deepEqual(b.answers.map((a) => [a.status, a.text.slice(0, 5)]), [[0, "late"], [1, "Error"]]);
  b.answers.length = 0;
  b.webgl_context_lost = true;
  call(b, "app_js/m.js", "ok");
  await settle();
  assert.equal(b.answers.length, 0);
});
