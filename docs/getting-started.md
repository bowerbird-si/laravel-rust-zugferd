# Getting started

Install the package for Laravel for Rust 0.7.

```sh
cargo add laravel-rust-zugferd@0.1.0
```

This example builds a complete invoice, checks it and reads the totals back. It needs no Laravel application.

```rust
//! Build a complete invoice, check it and read it back.

use laravel_rust_zugferd::{Document, Error, Profile, QuickDescriptor};

fn main() -> Result<(), Error> {
    let mut invoice = QuickDescriptor::new(Profile::EN16931);
    invoice
        .create_invoice("2026-001", "2026-01-15", "EUR", "")
        .set_supply_chain_event("2026-01-14")
        .set_seller("Example Studio", "9000", "Gent", "Voorbeeldstraat 1", "BE", "", "", "")
        .add_seller_tax_registration("BE0000000000", "VA")
        .set_buyer("Sample Shop", "1000", "Brussels", "Rue Exemple 2", "BE", "PO-17", "", "", "")
        .add_trade_line_item("1", "Website design", "75.00", "8", "HUR", "", "", "S", "VAT", "21")
        .add_trade_line_item("2", "Printed manual", "12.50", "2", "C62", "", "", "S", "VAT", "6")
        .set_payment_terms("Pay within 30 days", "2026-02-14");
    let xml = invoice.xml()?;

    let document = Document::read(&xml)?;
    assert!(document.validate().is_empty());
    let totals = document.get_document_summation();
    assert_eq!(totals.tax_basis_total_amount, "625.00");
    assert_eq!(totals.tax_total_amount, "127.50");
    assert_eq!(totals.grand_total_amount, "752.50");
    Ok(())
}
```

`QuickDescriptor` calculates the line totals, the VAT per rate and the invoice totals. Units and tax categories are the
codes of the standard: `HUR` is an hour, `C62` a piece and `S` the standard VAT category.

## Send a hybrid invoice from an application

A hybrid invoice is a normal PDF with the XML inside: people read the PDF, accounting software reads the XML.

Install the package with its `laravel` feature:

```sh
cargo add laravel-rust-zugferd@0.1.0 --features laravel
```

Add `adapter::Provider` to your application and inject `adapter::Service` in a handler.

```rust
use laravel::{
    container::Inject,
    http::{Response, StatusCode},
};
use laravel_rust_zugferd::{adapter::Service, pdf::PdfOptions};

/// Sends the printed invoice with its XML inside.
pub async fn download(zugferd: Inject<Service>) -> Result<Response, StatusCode> {
    let printed = std::fs::read("storage/app/invoices/2026-001.pdf").map_err(|_| StatusCode::NOT_FOUND)?;
    let xml =
        std::fs::read_to_string("storage/app/invoices/2026-001.xml").map_err(|_| StatusCode::NOT_FOUND)?;
    let invoice = zugferd
        .attach_pdf(&printed, &xml, PdfOptions::default())
        .map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    Ok(Response::new(invoice).with_header("content-type", "application/pdf"))
}
```

The source must be a PDF/A file. [Hybrid PDF invoices](hybrid-pdf.md) explains what it has to look like and how
to read one that you receive.

## Configuration

| Setting | Default | What it does |
| --- | --- | --- |
| `ZUGFERD_MAX_BYTES` | 10 MiB | Largest invoice XML. It can only be lowered. |
| `ZUGFERD_MAX_PDF_BYTES` | 32 MiB | Largest PDF. The maximum is 64 MiB. |

The service builds invoices in the EN 16931 profile. For another profile, call `Builder::new` or
`QuickDescriptor::new` with it.

Continue with [Building and reading invoices](invoices.md).
