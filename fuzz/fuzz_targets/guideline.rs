#![no_main]
use laravel_rust_zugferd::Document;
use libfuzzer_sys::fuzz_target;
fuzz_target!(|input: &str| {
    if input.len() <= 65536 {
        let xml = include_str!("../corpus/read/en16931.xml").replace("urn:cen.eu:en16931:2017", input);
        let _ = Document::read(&xml);
    }
});
