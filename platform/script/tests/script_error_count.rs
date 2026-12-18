//! `script_error_count()` counts reported script errors (brasa patch 10), so an app can say on
//! screen that its DSL did not load entirely. One `#[test]` on purpose: the counter is a process
//! global, and this file is its own process, so nothing else bumps it between reset and read.
//!
//! MUTATION (declared, 2026-12-18): removing the `note_reported_script_error` call in the
//! logging path of `ScriptVmBase::drain_errors` (vm.rs) turns `uncaptured_errors_are_counted`
//! red (counter stays 0); removing the one in the captured-sink path turns
//! `captured_errors_are_counted` red. Both were run and restored.

use makepad_script::*;

fn vm(capture: bool) -> ScriptVm<'static> {
    let host = Box::leak(Box::new(ScriptVmHost::new(0i32, ())));
    let mut vm = ScriptVm { host: host.host_context(), bx: Box::new(ScriptVmBase::new()) };
    if capture {
        vm.capture_errors();
    }
    vm
}

fn run(vm: &mut ScriptVm<'static>, code: &str) {
    vm.with_instruction_limit(500_000, |vm| vm.eval(ScriptMod::new("", "", "script_error_count", 0, 0, code, &[])));
}

#[test]
fn script_error_count_follows_reported_errors() {
    // A clean block leaves the counter at zero.
    reset_script_error_count();
    let mut clean = vm(true);
    run(&mut clean, "let a = 1\nlet b = a + 2\n");
    assert_eq!(script_error_count(), 0, "a clean block must not count");

    // Captured sink: the error is reported to the host, and counted.
    let mut cap = vm(true);
    run(&mut cap, "let a = no_such_name_xyz\n");
    let captured = cap.take_errors();
    assert!(!captured.is_empty(), "the probe code must produce an error");
    let after_captured = script_error_count();
    assert!(after_captured >= 1, "captured_errors_are_counted: got {after_captured}");

    // Logging path (no sink): also counted, and the counter adds up.
    let mut logged = vm(false);
    run(&mut logged, "let a = no_such_name_xyz\n");
    let after_logged = script_error_count();
    assert!(after_logged > after_captured, "uncaptured_errors_are_counted: {after_captured} -> {after_logged}");

    reset_script_error_count();
    assert_eq!(script_error_count(), 0);
}
