#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|src: &[u8]| {
    let _ = laravel_rust_zugferd::pdf::read_pdf(src);
});
