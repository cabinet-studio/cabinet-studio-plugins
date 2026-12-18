//! Text guest wrapping `fend-core` (the unit-aware calculator engine behind
//! https://github.com/printfn/fend, MIT-licensed; full license text in
//! `LICENSE-fend.md` next to this file) for the desktop plugin host.
//!
//! Host text protocol (see `docs/desktop-plugin-api.md`): the host writes the
//! expression into memory handed out by `cs_alloc`, calls `evaluate`, and
//! reads back a u32 little-endian length prefix followed by the UTF-8 result.
//! Any failure to evaluate returns -1, which the host surfaces as the tool's
//! `invalid_input` message. Each call runs in a fresh host store, so a new
//! `fend_core::Context` per call matches the numeric guests' no-state rule.

const MAX_RESULT_BYTES: usize = 512;

/// Hands the host `len` writable bytes in guest memory. The buffer is leaked
/// on purpose: the whole store is discarded after the single call.
#[no_mangle]
pub extern "C" fn cs_alloc(len: i32) -> i32 {
    if len < 0 {
        return -1;
    }
    let mut buf = vec![0u8; len as usize];
    let ptr = buf.as_mut_ptr() as i32;
    core::mem::forget(buf);
    ptr
}

/// Evaluates one expression and returns a pointer to the length-prefixed
/// result, or -1 when the expression cannot be evaluated.
#[no_mangle]
pub extern "C" fn evaluate(ptr: i32, len: i32) -> i32 {
    if ptr < 0 || len < 0 {
        return -1;
    }
    let bytes = unsafe { core::slice::from_raw_parts(ptr as *const u8, len as usize) };
    let Ok(expression) = core::str::from_utf8(bytes) else {
        return -1;
    };
    let mut context = fend_core::Context::new();
    let Ok(result) = fend_core::evaluate(expression, &mut context) else {
        return -1;
    };
    let text = result.get_main_result();
    if text.len() > MAX_RESULT_BYTES {
        return -1;
    }
    // Leaked like `cs_alloc`'s buffer: the store dies with the call.
    let mut buf = Vec::with_capacity(4 + text.len());
    buf.extend_from_slice(&(text.len() as u32).to_le_bytes());
    buf.extend_from_slice(text.as_bytes());
    let ptr = buf.as_ptr() as i32;
    core::mem::forget(buf);
    ptr
}
