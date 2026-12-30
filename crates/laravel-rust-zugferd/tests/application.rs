//! The invoice service inside a Laravel application.
#![cfg(feature = "laravel")]
use laravel::{
    Application,
    container::Inject,
    http::{Response, StatusCode},
    testing::MakesHttpRequests,
};
use laravel_rust_zugferd::{
    Document, Profile, QuickDescriptor,
    adapter::{Provider, Service},
    pdf::{PdfOptions, read_pdf},
};

fn invoice() -> Result<String, laravel_rust_zugferd::Error> {
    let mut invoice = QuickDescriptor::new(Profile::EN16931);
    invoice
        .create_invoice("2026-001", "2026-01-15", "EUR", "")
        .set_seller("Example Studio", "9000", "Gent", "", "BE", "", "", "")
        .set_buyer("Sample Shop", "1000", "Brussels", "", "BE", "PO-17", "", "", "")
        .add_trade_line_item(
            "1",
            "Website design",
            "75.00",
            "8",
            "HUR",
            "",
            "",
            "S",
            "VAT",
            "21",
        );
    invoice.xml()
}

async fn download(zugferd: Inject<Service>) -> Result<Response, StatusCode> {
    let source = include_bytes!("page.pdf");
    let xml = invoice().map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    let pdf = zugferd
        .attach_pdf(source, &xml, PdfOptions::default())
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    Ok(Response::new(pdf).with_header("content-type", "application/pdf"))
}

#[tokio::test]
async fn serves_a_hybrid_invoice() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(Provider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.get("/invoice", download);
            });
        })
        .create();
    let response = app.get("/api/invoice").await;
    response.assert_ok();
    let result = read_pdf(response.bytes()).unwrap();
    assert_eq!(result.document.get_document_information().document_no, "2026-001");
    assert_eq!(
        result.document.xml(),
        Document::read(&invoice().unwrap()).unwrap().xml()
    );
    assert!(result.files.is_empty());
}
