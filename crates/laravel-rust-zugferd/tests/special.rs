//! Currency, structured payment terms, shipping taxes and supporting documents.
use laravel_rust_zugferd::{
    Builder, Discount, Document, Error, LogisticsTax, Profile, SetDocumentInformationInput,
    SetDocumentSummationInput, SetForeignCurrencyInput,
};

#[test]
fn settlement() -> Result<(), Error> {
    let mut b = Builder::new(Profile::Extended);
    b.set_document_information(SetDocumentInformationInput {
        invoice_currency: "EUR",
        ..Default::default()
    });
    b.set_document_summation(SetDocumentSummationInput {
        tax_total_amount: "7",
        ..Default::default()
    });
    b.add_document_payment_term_xrechnung(
        "Test",
        "",
        "",
        &[
            Discount {
                days: 7,
                percent: "1.23",
                basis: "9",
            },
            Discount {
                days: 14,
                percent: "1",
                basis: "",
            },
        ],
    );
    b.add_document_logistics_service_charge(
        "Test",
        "1.23",
        &[
            LogisticsTax {
                type_code: "VAT",
                category_code: "S",
                rate: "21",
            },
            LogisticsTax {
                type_code: "VAT",
                category_code: "Z",
                rate: "0",
            },
        ],
    );
    for (amount, rate, want) in [
        ("10.02", "", "1.43143"),
        ("11", "", "1.57143"),
        ("11", "1.20", "1.2"),
    ] {
        b.set_foreign_currency(SetForeignCurrencyInput {
            foreign_currency_code: "USD",
            foreign_tax_amount: amount,
            exchange_rate: rate,
        });
        let xml = b.xml()?;
        assert_eq!(xml.matches("currencyID=\"USD\"").count(), 1);
        assert!(xml.contains(&format!("<ram:ConversionRate>{want}</ram:ConversionRate>")));
        assert_eq!(xml.matches("<ram:AppliedTradeTax>").count(), 2);
        assert!(
            xml.contains(
                "#SKONTO#TAGE=7#PROZENT=1.23#BASISBETRAG=9.00#\n#SKONTO#TAGE=14#PROZENT=1.00#\nTest"
            )
        );
    }
    Ok(())
}

#[test]
fn supporting_document() -> Result<(), Error> {
    let mut b = Builder::new(Profile::EN16931);
    b.add_document_invoice_supporting_document_with_file("DATA", "test.csv", "Test", b"TEST");
    let xml = b.xml()?;
    let d = Document::read(&xml)?;
    let refs = d.get_document_additional_referenced_document();
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].base64_data, "VEVTVA==");
    assert_eq!(refs[0].binary_mime_code, "text/csv");
    assert_eq!(refs[0].binary_filename, "test.csv");
    b.add_document_invoice_supporting_document_with_file("DATA", "../test.csv", "Test", b"TEST");
    assert!(b.xml().is_err());
    Ok(())
}

#[test]
fn repeated_setters() -> Result<(), Error> {
    use laravel_rust_zugferd::{
        AddDocumentPaymentTermInput, SetDocumentSellerAddressInput, SetDocumentSellerInput,
    };
    for (p, want) in [(Profile::EN16931, 1), (Profile::Extended, 2)] {
        let mut b = Builder::new(p);
        b.add_document_seller_id("UNUSED");
        b.set_document_position_line_summation("5");
        b.set_document_seller(SetDocumentSellerInput {
            name: "First",
            id: "OLD",
            ..Default::default()
        });
        b.set_document_seller(SetDocumentSellerInput {
            name: "Second",
            ..Default::default()
        });
        b.set_document_seller_address(SetDocumentSellerAddressInput {
            country: "DE",
            ..Default::default()
        });
        b.set_document_seller_address(Default::default());
        for description in ["First", "Second", ""] {
            b.add_document_payment_term(AddDocumentPaymentTermInput {
                description,
                ..Default::default()
            });
        }
        let xml = b.xml()?;
        let d = Document::read(&xml)?;
        assert_eq!(d.lines().count(), 0);
        assert_eq!(d.payment_terms().count(), want);
        assert!(!xml.contains("OLD"));
        assert!(xml.contains("<ram:CountryID>DE</ram:CountryID>"));
    }
    Ok(())
}
