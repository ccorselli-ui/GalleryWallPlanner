//! WebAssembly bridge: the page sends `key=value` lines, Rust answers with updates.
//! Memory is shared through two buffers: the page writes its request into the
//! input buffer, calls `call`, then reads the reply from the output buffer.

use std::cell::RefCell;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Make room for `len` bytes of request and return where to write them.
#[no_mangle]
pub extern "C" fn input_buffer(len: usize) -> *mut u8 {
    INPUT.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.resize(len, 0);
        b.as_mut_ptr()
    })
}

/// Run a tool. The request in the input buffer is `tool\n` followed by `key=value` lines.
/// Returns the reply length; read it from `output_ptr()`.
#[no_mangle]
pub extern "C" fn call() -> usize {
    let req = INPUT.with(|b| String::from_utf8_lossy(&b.borrow()).into_owned());
    let (tool, rest) = req.split_once('\n').unwrap_or((req.as_str(), ""));
    let reply = geom::handle(tool, rest);
    OUTPUT.with(|o| {
        let mut o = o.borrow_mut();
        *o = reply.into_bytes();
        o.len()
    })
}

#[no_mangle]
pub extern "C" fn output_ptr() -> *const u8 {
    OUTPUT.with(|o| o.borrow().as_ptr())
}
