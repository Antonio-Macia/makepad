//! Generic bridge from Rust to JavaScript modules shipped by the app (web only).
//!
//! # Why this exists
//!
//! Some browser APIs can only be reached from JavaScript: WebCrypto, WebAuthn, the
//! asynchronous clipboard, Web Share, IndexedDB holding a non-extractable `CryptoKey`.
//! Each of them used to need its own patch to this platform layer. This is the one
//! door for all of them: the app ships plain ES modules next to the wasm and calls
//! their exports by name.
//!
//! ```ignore
//! let id = cx.app_js_call("app_js/eco.js", "eco", "hello", vec![1, 2, 3]);
//! // later, in handle_event:
//! if let Event::AppJsResult(results) = event { /* results[i].request_id == id */ }
//! ```
//!
//! # Where the modules come from
//!
//! Nothing new in `cargo makepad wasm`: it already copies `[package.metadata.makepad.web]
//! js_dirs` of the app to `app_js/` and the `resources/` folder of every dependency to
//! `<crate>/resources/`. The dispatcher (`FromWasmAppJsCall` in `web.js`) only accepts
//! `app_js/<name>.js` and `<crate>/resources/js/<name>.js`, resolved against the page.
//!
//! # Rules that are easy to break (the JS half documents the rest)
//!
//! - **One answer per request id, and Rust does not trust JS for it.** The pending ids
//!   are kept here; an answer with an unknown or repeated id is logged and dropped, so
//!   a misbehaving module cannot make the app see a result twice.
//! - **No timeouts here.** A module that never answers (or a lost WebGL context, which
//!   drops the answer) leaves the id pending for ever: the caller owns the deadline.
//! - **`text` crosses the message bridge as UTF-16 code units**, like every other
//!   string in it: characters outside the BMP do not survive. Anything that is not
//!   plain BMP text (and every secret) goes in `data`.
//! - The message pair is registered in `init_cx_os` with the platform's own, because
//!   JavaScript builds the message classes before any app code runs.

use {
    crate::{
        cx::Cx,
        event::{AppJsRequestId, AppJsResult, Event},
        makepad_wasm_bridge::*,
    },
    std::collections::HashSet,
};

/// Rust → JS: call `function` of the app module `module`.
#[derive(FromWasm)]
pub struct FromWasmAppJsCall {
    pub request_id_lo: u32,
    pub request_id_hi: u32,
    pub module: String,
    pub function: String,
    pub text: String,
    pub data: WasmDataU8,
}

/// JS → Rust: the single answer to a [`FromWasmAppJsCall`]. `status` as in [`AppJsResult`].
#[derive(ToWasm)]
pub struct ToWasmAppJsResult {
    pub request_id_lo: u32,
    pub request_id_hi: u32,
    pub status: u32,
    pub text: String,
    pub data: WasmDataU8,
}

/// The calls that have not been answered yet (lives in `CxOs`).
#[derive(Default)]
pub struct CxAppJs {
    last_id: u64,
    pending: HashSet<u64>,
}

impl Cx {
    /// Calls `function({text, data})` of the JavaScript module `module` and returns the
    /// id its answer will carry in [`Event::AppJsResult`]. Exactly one answer per call.
    ///
    /// `module` is a path relative to the page: `app_js/<name>.js` or
    /// `<crate>/resources/js/<name>.js` (lowercase, digits and `_` only); anything else
    /// is answered with status 4 without loading it. The reserved function name
    /// `precargar` only loads the module: a later call made from a user gesture then
    /// runs synchronously inside that gesture, which WebAuthn and the clipboard require.
    pub fn app_js_call(
        &mut self,
        module: &str,
        function: &str,
        text: &str,
        data: Vec<u8>,
    ) -> AppJsRequestId {
        self.os.app_js.last_id += 1;
        let id = self.os.app_js.last_id;
        self.os.app_js.pending.insert(id);
        self.os.from_wasm(FromWasmAppJsCall {
            request_id_lo: id as u32,
            request_id_hi: (id >> 32) as u32,
            module: module.to_string(),
            function: function.to_string(),
            text: text.to_string(),
            data: WasmDataU8::from_vec_u8(data),
        });
        AppJsRequestId(id)
    }

    /// Delivers one answer as an event, unless its id is not pending (never issued, or
    /// already answered): that is a bug or an attack in the JS half, and the app must
    /// not act on it.
    pub(crate) fn app_js_result(&mut self, tw: ToWasmAppJsResult) {
        let id = tw.request_id_lo as u64 | ((tw.request_id_hi as u64) << 32);
        if !self.os.app_js.pending.remove(&id) {
            crate::error!("app js result with unknown or repeated request id {id}: dropped");
            return;
        }
        self.call_event_handler(&Event::AppJsResult(vec![AppJsResult {
            request_id: AppJsRequestId(id),
            status: tw.status,
            text: tw.text,
            data: tw.data.into_vec_u8(),
        }]));
    }
}
