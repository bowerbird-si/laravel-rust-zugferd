//! Build a complete invoice, check it and read it back.

use laravel_rust_zugferd::{Document, Error, Profile, QuickDescriptor};

fn main() -> Result<(), Error> {
    let mut invoice = QuickDescriptor::new(Profile::EN16931);
    invoice
        .create_invoice("2026-001", "2026-01-15", "EUR", "")
        .set_supply_chain_event("2026-01-14")
        .set_seller(
            "Example Studio",
            "9000",
            "Gent",
            "Voorbeeldstraat 1",
            "BE",
            "",
            "",
            "",
        )
        .add_seller_tax_registration("BE0000000000", "VA")
        .set_buyer(
            "Sample Shop",
            "1000",
            "Brussels",
            "Rue Exemple 2",
            "BE",
            "PO-17",
            "",
            "",
            "",
        )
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
        )
        .add_trade_line_item(
            "2",
            "Printed manual",
            "12.50",
            "2",
            "C62",
            "",
            "",
            "S",
            "VAT",
            "6",
        )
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
