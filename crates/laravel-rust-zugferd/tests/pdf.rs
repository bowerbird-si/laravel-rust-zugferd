//! Hybrid invoice round trips.
use laravel_rust_zugferd::{Document, Profile, QuickDescriptor, pdf::*};
#[test]
fn hybrid() -> PdfResult<()> {
    use Profile::*;
    for p in [
        Minimum,
        BasicWL,
        Basic,
        EN16931,
        Extended,
        XRechnung12,
        XRechnung20,
        XRechnung21,
        XRechnung22,
        XRechnung23,
        XRechnung30,
    ] {
        let mut q = QuickDescriptor::new(p);
        q.create_invoice("TEST", "2026-01-02", "EUR", "")
            .set_seller("Test & Co", "00000", "Test", "Test", "DE", "", "", "")
            .set_buyer("Buyer", "00000", "Test", "Test", "DE", "", "", "", "");
        q.add_trade_line_item_with_discount("1", "Test", "12", "1", "Discount", "2", "C62", "S", "VAT", "20")
            .set_prepaid_amount("1");
        let x = q.xml()?;
        let d = Document::read(&x)?;
        assert_eq!(d.get_document_summation().grand_total_amount, "27.60");
        assert!(d.json().is_object());
        let mini = Document::read(&d.convert(Minimum)?)?;
        assert_eq!(mini.profile(), Minimum);
        assert_eq!(mini.lines().count(), 0);
        let opts = PdfOptions {
            title: "%3$s %1$s",
            show_attachments: true,
            extra: vec![Attachment {
                name: "test.csv".into(),
                mime: "text/csv".into(),
                data: b"test".to_vec(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let src = include_bytes!("page.pdf");
        let b = d.attach_pdf(src, opts)?;
        assert!(b.starts_with(src));
        assert!(String::from_utf8_lossy(&b).contains("Test &amp; Co TEST"));
        let r = read_pdf(&b)?;
        assert_eq!(r.document.xml(), x);
        assert_eq!(r.files.len(), 1);
        assert_eq!(r.files[0].data, b"test");
        assert!(d.attach_pdf(&b, Default::default()).is_err());
    }
    Ok(())
}

#[test]
fn number_settings() -> PdfResult<()> {
    use laravel_rust_zugferd::{AddNewPositionInput, Builder, SetDocumentPositionNetPriceInput, Settings};
    let mut s = Settings {
        amount: 0,
        thousands: " ".into(),
        ..Default::default()
    };
    s.set_unit_amount_decimals(4);
    let mut b = Builder::new(Profile::Extended);
    b.with_settings(s)
        .add_new_position(AddNewPositionInput {
            lineid: "1",
            ..Default::default()
        })
        .set_document_position_net_price(SetDocumentPositionNetPriceInput {
            amount: "2.34567",
            ..Default::default()
        })
        .set_document_position_line_summation("1234.56");
    let xml = b.xml()?;
    assert!(xml.contains(">2.3457<") && xml.contains(">1 235<"));
    Ok(())
}
