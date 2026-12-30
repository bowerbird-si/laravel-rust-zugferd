#![no_main]
use laravel_rust_zugferd::Document;
use libfuzzer_sys::fuzz_target;
fuzz_target!(|input: &str| {
    if let Ok(doc) = Document::read(input) {
        let _ = doc.issue_date();
        for line in doc.lines() {
            let _ = line.field("SpecifiedTradeProduct").and_then(|e| e.field("Name"));
        }
    }
});
