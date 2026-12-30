#![no_main]
use laravel_rust_zugferd::{Builder, Document, Profile};
use libfuzzer_sys::fuzz_target;
fuzz_target!(|src: &[u8]| {
    if let Ok(x) = Builder::new(Profile::EN16931).xml()
        && let Ok(d) = Document::read(&x)
    {
        let _ = d.attach_pdf(src, Default::default());
    }
});
