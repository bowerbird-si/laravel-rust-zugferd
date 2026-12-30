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
        let mut json = Vec::new();
        d.json(&mut json)?;
        assert!(serde_json::from_slice::<serde_json::Value>(&json)?.is_object());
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

#[test]
fn quick_amounts() -> PdfResult<()> {
    for (price, qty, want) in [
        ("10.991", "25", "274.78"),
        ("3.135", "3205", "10047.68"),
        ("1.005", "1", "1.01"),
        ("14.75", "41.26", "608.59"),
        ("5.00", "3.759", "18.80"),
        ("-1.005", "1", "-1.01"),
    ] {
        let mut q = QuickDescriptor::new(Profile::EN16931);
        q.add_trade_line_item("1", "Test", price, qty, "C62", "0", "", "S", "VAT", "19");
        let d = Document::read(&q.xml()?)?;
        assert_eq!(d.get_document_summation().line_total_amount, want);
    }
    let mut q = QuickDescriptor::new(Profile::EN16931);
    for rate in ["19", "19.0", "19.00"] {
        q.add_trade_line_item("1", "Test", "0.03", "1", "C62", "0", "", "S", "VAT", rate);
    }
    let d = Document::read(&q.xml()?)?;
    assert_eq!(d.taxes().count(), 1);
    assert_eq!(d.get_document_summation().tax_total_amount, "0.02");
    let mut q = QuickDescriptor::new(Profile::EN16931);
    q.add_trade_line_item(
        "1",
        "Test",
        "999999999999",
        "999999999999",
        "C62",
        "0",
        "",
        "S",
        "VAT",
        "19",
    );
    assert!(q.xml().is_err());
    let mut q = QuickDescriptor::new(Profile::EN16931);
    q.set_vat_exemption_reason("E", "VAT", "0", "", "Test");
    assert!(q.xml().is_err());
    Ok(())
}
#[test]
fn pdf_catalog() -> PdfResult<()> {
    fn change(src: &[u8], key: &[u8], value: &[u8]) -> PdfResult<Vec<u8>> {
        let mut out = src.to_vec();
        let i = src
            .windows(key.len())
            .position(|v| v == key)
            .ok_or("missing field")?;
        out[i..i + key.len()].copy_from_slice(value);
        Ok(out)
    }
    let src = include_bytes!("page.pdf");
    let mut q = QuickDescriptor::new(Profile::EN16931);
    q.create_invoice("TEST", "2026-01-02", "EUR", "");
    let d = Document::read(&q.xml()?)?;
    let form = change(src, b"/Metadata", b"/AcroForm")?;
    for input in [
        &[&b"X"[..], &src[..]].concat(),
        &change(src, b"/Size 7", b"/Size 2")?,
        &form,
    ] {
        assert!(d.attach_pdf(input, Default::default()).is_err());
    }
    let out = d.attach_pdf(
        &form,
        PdfOptions {
            allow_catalog_loss: true,
            ..Default::default()
        },
    )?;
    assert!(String::from_utf8_lossy(&out).contains("/ID [<0123456789abcdef0123456789abcdef>"));
    assert!(read_pdf(&change(&out, b"/F (factur-x.xml)", b"/F (different.xx)")?).is_err());
    let mut indirect = change(&out, b"/F (factur-x.xml)", b"/F 7 0 R         ")?;
    let start = indirect
        .windows(8)
        .position(|v| v == b"7 0 obj\n")
        .ok_or("Info")?
        + 8;
    let end = start
        + indirect[start..]
            .windows(6)
            .position(|v| v == b"endobj")
            .ok_or("endobj")?;
    indirect[start..end].fill(b' ');
    indirect[start..start + 14].copy_from_slice(b"(factur-x.xml)");
    read_pdf(&indirect)?;
    let varied = change(src, b"/Contents 4 0 R", b"/Contents 9 0 R")?;
    let varied = change(
        &varied,
        b"<0123456789abcdef0123456789abcdef>",
        b"<                                >",
    )?;
    let revised = d.attach_pdf(&varied, Default::default())?;
    assert!(String::from_utf8_lossy(&revised).contains("xref\n10 6\n"));
    assert!(read_pdf(&change(&out, b"/UF 10 0 R", b"/UF 11 0 R")?).is_err());
    let a = Attachment {
        name: "../file\\a\r\n:".into(),
        ..Default::default()
    };
    assert_eq!(a.safe_name(), "_file_a___");
    Ok(())
}

#[test]
fn associated_streams() -> PdfResult<()> {
    let mut q = QuickDescriptor::new(Profile::EN16931);
    q.create_invoice("TEST", "2026-01-02", "EUR", "");
    let d = Document::read(&q.xml()?)?;
    let extra = (0..63)
        .map(|i| Attachment {
            name: format!("a{i:02}.txt"),
            data: b"test".to_vec(),
            ..Default::default()
        })
        .collect();
    let mut out = d.attach_pdf(
        include_bytes!("page.pdf"),
        PdfOptions {
            extra,
            ..Default::default()
        },
    )?;
    for i in (12..=134).step_by(2) {
        let old = format!("/EF << /F {i} 0 R /UF {i} 0 R");
        let width = i.to_string().len();
        let new_ref = format!("/EF << /F {0:width$} 0 R /UF {0:width$} 0 R", 10);
        let j = out
            .windows(old.len())
            .position(|v| v == old.as_bytes())
            .ok_or("missing stream")?;
        out[j..j + old.len()].copy_from_slice(new_ref.as_bytes());
    }
    assert!(read_pdf(&out).is_err());
    Ok(())
}
#[test]
fn document_attributes() {
    use laravel_rust_zugferd::{Error, LimitKind};
    let attrs = (0..64).map(|i| format!(r#" a{i}="""#)).collect::<String>();
    let data = format!("<root>{}</root>", format!("<a{attrs}/>").repeat(3126));
    assert!(matches!(
        Document::read(&data),
        Err(Error::LimitExceeded {
            kind: LimitKind::MaxTotalAttributes,
            ..
        })
    ));
}
