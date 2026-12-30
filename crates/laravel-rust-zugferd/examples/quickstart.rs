//! Build a header and read it back.

use laravel_rust_zugferd::{Builder, Document, Error, Profile, SetDocumentInformationInput};

fn main() -> Result<(), Error> {
    let mut invoice = Builder::new(Profile::EN16931);
    invoice.set_document_information(SetDocumentInformationInput {
        document_no: "DEMO-1",
        document_type_code: "380",
        document_date: "2026-01-15",
        invoice_currency: "EUR",
        ..Default::default()
    });
    let xml = invoice.xml()?;
    let document = Document::read(&xml)?;
    assert_eq!(document.get_document_information().document_no, "DEMO-1");
    Ok(())
}
