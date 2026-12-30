//! Compare the public builder calls with PHP's serialized bytes.
use laravel_rust_zugferd as z;
use serde_json::Value;
use sha2::{Digest, Sha256};

#[test]
fn php_setters() -> Result<(), Box<dyn std::error::Error>> {
    let fixture: Value = serde_json::from_str(include_str!("../../../conformance/fixtures/setters.json"))?;
    let cases = fixture["cases"].as_array().ok_or("missing cases")?;
    assert_eq!(cases.len(), 182);
    for case in cases {
        let ops: Vec<Vec<String>> = serde_json::from_value(case["out"]["ops"].clone())?;
        let outputs = case["out"]["outputs"].as_array().ok_or("missing profiles")?;
        assert_eq!(outputs.len(), 6);
        for want in outputs {
            let profile = want["profile"].as_u64().ok_or("missing profile")? as usize;
            let xml = make_xml(profile, &ops)?;
            assert_eq!(
                format!("{:x}", Sha256::digest(xml.as_bytes())),
                want["sha256"],
                "{} profile {}",
                case["id"],
                profile
            );
        }
    }
    Ok(())
}

#[test]
fn php_reader() -> Result<(), Box<dyn std::error::Error>> {
    let fixture: Value = serde_json::from_str(include_str!("../../../conformance/fixtures/reader.json"))?;
    let cases = fixture["cases"].as_array().ok_or("missing cases")?;
    assert_eq!(cases.len(), 14);
    for case in cases {
        let xml = case["out"]["xml"].as_str().ok_or("missing XML")?;
        let got = z::Document::read(xml).ok().map(|doc| doc.profile() as u64);
        assert_eq!(got, case["out"]["profile"].as_u64(), "{}", case["id"]);
    }
    Ok(())
}

#[allow(clippy::field_reassign_with_default)]
fn make_xml(profile: usize, ops: &[Vec<String>]) -> Result<String, z::Error> {
    use z::Profile::*;
    let mut b = z::Builder::new(
        [
            Basic,
            BasicWL,
            EN16931,
            Extended,
            XRechnung12,
            XRechnung20,
            XRechnung21,
            XRechnung22,
            Minimum,
            XRechnung23,
            XRechnung30,
        ][profile],
    );
    for op in ops {
        let arg = |i: usize| op.get(i + 1).map(|s| s.as_str()).unwrap_or_default();
        match op[0].as_str() {
            "setDocumentInformation" => {
                let mut v = z::SetDocumentInformationInput::default();
                v.document_no = arg(0);
                v.document_type_code = arg(1);
                v.document_date = arg(2);
                v.invoice_currency = arg(3);
                v.document_name = arg(4);
                v.document_language = arg(5);
                v.effective_specified_period = arg(6);
                b.set_document_information(v);
            }
            "setDocumentGeneralPaymentInformation" => {
                let mut v = z::SetDocumentGeneralPaymentInformationInput::default();
                v.creditor_reference_id = arg(0);
                v.payment_reference = arg(1);
                b.set_document_general_payment_information(v);
            }
            "setDocumentBuyerReference" => {
                b.set_document_buyer_reference(arg(0));
            }
            "setDocumentRoutingId" => {
                b.set_document_routing_id(arg(0));
            }
            "setDocumentBusinessProcess" => {
                b.set_document_business_process(arg(0));
            }
            "setIsDocumentCopy" => {
                b.set_is_document_copy();
            }
            "setIsTestDocument" => {
                b.set_is_test_document();
            }
            "setForeignCurrency" => {
                let mut v = z::SetForeignCurrencyInput::default();
                v.foreign_currency_code = arg(0);
                v.foreign_tax_amount = arg(1);
                v.exchange_rate = arg(2);
                b.set_foreign_currency(v);
            }
            "addDocumentNote" => {
                let mut v = z::AddDocumentNoteInput::default();
                v.content = arg(0);
                v.content_code = arg(1);
                v.subject_code = arg(2);
                b.add_document_note(v);
            }
            "setDocumentSeller" => {
                let mut v = z::SetDocumentSellerInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_seller(v);
            }
            "addDocumentSellerId" => {
                b.add_document_seller_id(arg(0));
            }
            "addDocumentSellerGlobalId" => {
                let mut v = z::AddDocumentSellerGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_seller_global_id(v);
            }
            "addDocumentSellerTaxRegistration" => {
                let mut v = z::AddDocumentSellerTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_seller_tax_registration(v);
            }
            "addDocumentSellerVATRegistrationNumber" => {
                b.add_document_seller_vatregistration_number(arg(0));
            }
            "addDocumentSellerTaxNumber" => {
                b.add_document_seller_tax_number(arg(0));
            }
            "setDocumentSellerAddress" => {
                let mut v = z::SetDocumentSellerAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_seller_address(v);
            }
            "setDocumentSellerLegalOrganisation" => {
                let mut v = z::SetDocumentSellerLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_seller_legal_organisation(v);
            }
            "setDocumentSellerContact" => {
                let mut v = z::SetDocumentSellerContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_seller_contact(v);
            }
            "addDocumentSellerContact" => {
                let mut v = z::AddDocumentSellerContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_seller_contact(v);
            }
            "setDocumentSellerCommunication" => {
                let mut v = z::SetDocumentSellerCommunicationInput::default();
                v.uri_scheme = arg(0);
                v.uri = arg(1);
                b.set_document_seller_communication(v);
            }
            "setDocumentBuyer" => {
                let mut v = z::SetDocumentBuyerInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_buyer(v);
            }
            "addDocumentBuyerId" => {
                b.add_document_buyer_id(arg(0));
            }
            "addDocumentBuyerGlobalId" => {
                let mut v = z::AddDocumentBuyerGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_buyer_global_id(v);
            }
            "addDocumentBuyerTaxRegistration" => {
                let mut v = z::AddDocumentBuyerTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_buyer_tax_registration(v);
            }
            "addDocumentBuyerVATRegistrationNumber" => {
                b.add_document_buyer_vatregistration_number(arg(0));
            }
            "addDocumentBuyerTaxNumber" => {
                b.add_document_buyer_tax_number(arg(0));
            }
            "setDocumentBuyerAddress" => {
                let mut v = z::SetDocumentBuyerAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_buyer_address(v);
            }
            "setDocumentBuyerLegalOrganisation" => {
                let mut v = z::SetDocumentBuyerLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_buyer_legal_organisation(v);
            }
            "setDocumentBuyerContact" => {
                let mut v = z::SetDocumentBuyerContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_buyer_contact(v);
            }
            "addDocumentBuyerContact" => {
                let mut v = z::AddDocumentBuyerContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_buyer_contact(v);
            }
            "setDocumentBuyerCommunication" => {
                let mut v = z::SetDocumentBuyerCommunicationInput::default();
                v.uri_scheme = arg(0);
                v.uri = arg(1);
                b.set_document_buyer_communication(v);
            }
            "setDocumentSellerTaxRepresentativeTradeParty" => {
                let mut v = z::SetDocumentSellerTaxRepresentativeTradePartyInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_seller_tax_representative_trade_party(v);
            }
            "addDocumentSellerTaxRepresentativeGlobalId" => {
                let mut v = z::AddDocumentSellerTaxRepresentativeGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_seller_tax_representative_global_id(v);
            }
            "addDocumentSellerTaxRepresentativeTaxRegistration" => {
                let mut v = z::AddDocumentSellerTaxRepresentativeTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_seller_tax_representative_tax_registration(v);
            }
            "setDocumentSellerTaxRepresentativeAddress" => {
                let mut v = z::SetDocumentSellerTaxRepresentativeAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_seller_tax_representative_address(v);
            }
            "setDocumentSellerTaxRepresentativeLegalOrganisation" => {
                let mut v = z::SetDocumentSellerTaxRepresentativeLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_seller_tax_representative_legal_organisation(v);
            }
            "setDocumentSellerTaxRepresentativeContact" => {
                let mut v = z::SetDocumentSellerTaxRepresentativeContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_seller_tax_representative_contact(v);
            }
            "addDocumentSellerTaxRepresentativeContact" => {
                let mut v = z::AddDocumentSellerTaxRepresentativeContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_seller_tax_representative_contact(v);
            }
            "setDocumentBuyerTaxRepresentativeTradeParty" => {
                let mut v = z::SetDocumentBuyerTaxRepresentativeTradePartyInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_buyer_tax_representative_trade_party(v);
            }
            "addDocumentBuyerTaxRepresentativeGlobalId" => {
                let mut v = z::AddDocumentBuyerTaxRepresentativeGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_buyer_tax_representative_global_id(v);
            }
            "addDocumentBuyerTaxRepresentativeTaxRegistration" => {
                let mut v = z::AddDocumentBuyerTaxRepresentativeTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_buyer_tax_representative_tax_registration(v);
            }
            "setDocumentBuyerTaxRepresentativeAddress" => {
                let mut v = z::SetDocumentBuyerTaxRepresentativeAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_buyer_tax_representative_address(v);
            }
            "setDocumentBuyerTaxRepresentativeLegalOrganisation" => {
                let mut v = z::SetDocumentBuyerTaxRepresentativeLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_buyer_tax_representative_legal_organisation(v);
            }
            "setDocumentBuyerTaxRepresentativeContact" => {
                let mut v = z::SetDocumentBuyerTaxRepresentativeContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_buyer_tax_representative_contact(v);
            }
            "addDocumentBuyerTaxRepresentativeContact" => {
                let mut v = z::AddDocumentBuyerTaxRepresentativeContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_buyer_tax_representative_contact(v);
            }
            "setDocumentProductEndUser" => {
                let mut v = z::SetDocumentProductEndUserInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_product_end_user(v);
            }
            "addDocumentProductEndUserGlobalId" => {
                let mut v = z::AddDocumentProductEndUserGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_product_end_user_global_id(v);
            }
            "addDocumentProductEndUserTaxRegistration" => {
                let mut v = z::AddDocumentProductEndUserTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_product_end_user_tax_registration(v);
            }
            "setDocumentProductEndUserAddress" => {
                let mut v = z::SetDocumentProductEndUserAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_product_end_user_address(v);
            }
            "setDocumentProductEndUserLegalOrganisation" => {
                let mut v = z::SetDocumentProductEndUserLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_product_end_user_legal_organisation(v);
            }
            "setDocumentProductEndUserContact" => {
                let mut v = z::SetDocumentProductEndUserContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_product_end_user_contact(v);
            }
            "addDocumentProductEndUserContact" => {
                let mut v = z::AddDocumentProductEndUserContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_product_end_user_contact(v);
            }
            "setDocumentShipTo" => {
                let mut v = z::SetDocumentShipToInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_ship_to(v);
            }
            "addDocumentShipTolId" => {
                b.add_document_ship_tol_id(arg(0));
            }
            "addDocumentShipToGlobalId" => {
                let mut v = z::AddDocumentShipToGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_ship_to_global_id(v);
            }
            "addDocumentShipToTaxRegistration" => {
                let mut v = z::AddDocumentShipToTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_ship_to_tax_registration(v);
            }
            "setDocumentShipToAddress" => {
                let mut v = z::SetDocumentShipToAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_ship_to_address(v);
            }
            "setDocumentShipToLegalOrganisation" => {
                let mut v = z::SetDocumentShipToLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_ship_to_legal_organisation(v);
            }
            "setDocumentShipToContact" => {
                let mut v = z::SetDocumentShipToContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_ship_to_contact(v);
            }
            "addDocumentShipToContact" => {
                let mut v = z::AddDocumentShipToContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_ship_to_contact(v);
            }
            "setDocumentUltimateShipTo" => {
                let mut v = z::SetDocumentUltimateShipToInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_ultimate_ship_to(v);
            }
            "addDocumentUltimateShipToId" => {
                b.add_document_ultimate_ship_to_id(arg(0));
            }
            "addDocumentUltimateShipToGlobalId" => {
                let mut v = z::AddDocumentUltimateShipToGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_ultimate_ship_to_global_id(v);
            }
            "addDocumentUltimateShipToTaxRegistration" => {
                let mut v = z::AddDocumentUltimateShipToTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_ultimate_ship_to_tax_registration(v);
            }
            "setDocumentUltimateShipToAddress" => {
                let mut v = z::SetDocumentUltimateShipToAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_ultimate_ship_to_address(v);
            }
            "setDocumentUltimateShipToLegalOrganisation" => {
                let mut v = z::SetDocumentUltimateShipToLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_ultimate_ship_to_legal_organisation(v);
            }
            "setDocumentUltimateShipToContact" => {
                let mut v = z::SetDocumentUltimateShipToContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_ultimate_ship_to_contact(v);
            }
            "addDocumentUltimateShipToContact" => {
                let mut v = z::AddDocumentUltimateShipToContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_ultimate_ship_to_contact(v);
            }
            "setDocumentShipFrom" => {
                let mut v = z::SetDocumentShipFromInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_ship_from(v);
            }
            "addDocumentShipFromId" => {
                b.add_document_ship_from_id(arg(0));
            }
            "addDocumentShipFromGlobalId" => {
                let mut v = z::AddDocumentShipFromGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_ship_from_global_id(v);
            }
            "addDocumentShipFromTaxRegistration" => {
                let mut v = z::AddDocumentShipFromTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_ship_from_tax_registration(v);
            }
            "setDocumentShipFromAddress" => {
                let mut v = z::SetDocumentShipFromAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_ship_from_address(v);
            }
            "setDocumentShipFromLegalOrganisation" => {
                let mut v = z::SetDocumentShipFromLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_ship_from_legal_organisation(v);
            }
            "setDocumentShipFromContact" => {
                let mut v = z::SetDocumentShipFromContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_ship_from_contact(v);
            }
            "addDocumentShipFromContact" => {
                let mut v = z::AddDocumentShipFromContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_ship_from_contact(v);
            }
            "setDocumentInvoicer" => {
                let mut v = z::SetDocumentInvoicerInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_invoicer(v);
            }
            "addDocumentInvoicerId" => {
                b.add_document_invoicer_id(arg(0));
            }
            "addDocumentInvoicerGlobalId" => {
                let mut v = z::AddDocumentInvoicerGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_invoicer_global_id(v);
            }
            "addDocumentInvoicerTaxRegistration" => {
                let mut v = z::AddDocumentInvoicerTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_invoicer_tax_registration(v);
            }
            "setDocumentInvoicerAddress" => {
                let mut v = z::SetDocumentInvoicerAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_invoicer_address(v);
            }
            "setDocumentInvoicerLegalOrganisation" => {
                let mut v = z::SetDocumentInvoicerLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_invoicer_legal_organisation(v);
            }
            "setDocumentInvoicerContact" => {
                let mut v = z::SetDocumentInvoicerContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_invoicer_contact(v);
            }
            "addDocumentInvoicerContact" => {
                let mut v = z::AddDocumentInvoicerContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_invoicer_contact(v);
            }
            "setDocumentInvoicee" => {
                let mut v = z::SetDocumentInvoiceeInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_invoicee(v);
            }
            "addDocumentInvoiceeId" => {
                b.add_document_invoicee_id(arg(0));
            }
            "addDocumentInvoiceeGlobalId" => {
                let mut v = z::AddDocumentInvoiceeGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_invoicee_global_id(v);
            }
            "addDocumentInvoiceeTaxRegistration" => {
                let mut v = z::AddDocumentInvoiceeTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_invoicee_tax_registration(v);
            }
            "setDocumentInvoiceeAddress" => {
                let mut v = z::SetDocumentInvoiceeAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_invoicee_address(v);
            }
            "setDocumentInvoiceeLegalOrganisation" => {
                let mut v = z::SetDocumentInvoiceeLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_invoicee_legal_organisation(v);
            }
            "setDocumentInvoiceeContact" => {
                let mut v = z::SetDocumentInvoiceeContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_invoicee_contact(v);
            }
            "addDocumentInvoiceeContact" => {
                let mut v = z::AddDocumentInvoiceeContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_invoicee_contact(v);
            }
            "setDocumentPayee" => {
                let mut v = z::SetDocumentPayeeInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_payee(v);
            }
            "addDocumentPayeeId" => {
                b.add_document_payee_id(arg(0));
            }
            "addDocumentPayeeGlobalId" => {
                let mut v = z::AddDocumentPayeeGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_payee_global_id(v);
            }
            "addDocumentPayeeTaxRegistration" => {
                let mut v = z::AddDocumentPayeeTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_payee_tax_registration(v);
            }
            "setDocumentPayeeAddress" => {
                let mut v = z::SetDocumentPayeeAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_payee_address(v);
            }
            "setDocumentPayeeLegalOrganisation" => {
                let mut v = z::SetDocumentPayeeLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_payee_legal_organisation(v);
            }
            "setDocumentPayeeContact" => {
                let mut v = z::SetDocumentPayeeContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_payee_contact(v);
            }
            "addDocumentPayeeContact" => {
                let mut v = z::AddDocumentPayeeContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_payee_contact(v);
            }
            "setDocumentDeliveryTerms" => {
                b.set_document_delivery_terms(arg(0));
            }
            "setDocumentSellerOrderReferencedDocument" => {
                let mut v = z::SetDocumentSellerOrderReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.issue_date = arg(1);
                b.set_document_seller_order_referenced_document(v);
            }
            "setDocumentBuyerOrderReferencedDocument" => {
                let mut v = z::SetDocumentBuyerOrderReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.issue_date = arg(1);
                b.set_document_buyer_order_referenced_document(v);
            }
            "setDocumentQuotationReferencedDocument" => {
                let mut v = z::SetDocumentQuotationReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.issue_date = arg(1);
                b.set_document_quotation_referenced_document(v);
            }
            "setDocumentContractReferencedDocument" => {
                let mut v = z::SetDocumentContractReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.issue_date = arg(1);
                b.set_document_contract_referenced_document(v);
            }
            "addDocumentInvoiceSupportingDocumentWithUri" => {
                let mut v = z::AddDocumentInvoiceSupportingDocumentWithUriInput::default();
                v.issuer_assigned_id = arg(0);
                v.uri_id = arg(1);
                v.name = arg(2);
                b.add_document_invoice_supporting_document_with_uri(v);
            }
            "addDocumentTenderOrLotReferenceDocument" => {
                b.add_document_tender_or_lot_reference_document(arg(0));
            }
            "addDocumentInvoicedObjectReferenceDocument" => {
                let mut v = z::AddDocumentInvoicedObjectReferenceDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.ref_type_code = arg(1);
                b.add_document_invoiced_object_reference_document(v);
            }
            "setDocumentInvoiceReferencedDocument" => {
                let mut v = z::SetDocumentInvoiceReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.type_code = arg(1);
                v.issue_date = arg(2);
                b.set_document_invoice_referenced_document(v);
            }
            "addDocumentInvoiceReferencedDocument" => {
                let mut v = z::AddDocumentInvoiceReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.type_code = arg(1);
                v.issue_date = arg(2);
                b.add_document_invoice_referenced_document(v);
            }
            "setDocumentProcuringProject" => {
                let mut v = z::SetDocumentProcuringProjectInput::default();
                v.id = arg(0);
                v.name = arg(1);
                b.set_document_procuring_project(v);
            }
            "addDocumentUltimateCustomerOrderReferencedDocument" => {
                let mut v = z::AddDocumentUltimateCustomerOrderReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.issue_date = arg(1);
                b.add_document_ultimate_customer_order_referenced_document(v);
            }
            "setDocumentSupplyChainEvent" => {
                b.set_document_supply_chain_event(arg(0));
            }
            "setDocumentDespatchAdviceReferencedDocument" => {
                let mut v = z::SetDocumentDespatchAdviceReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.issue_date = arg(1);
                b.set_document_despatch_advice_referenced_document(v);
            }
            "setDocumentReceivingAdviceReferencedDocument" => {
                let mut v = z::SetDocumentReceivingAdviceReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.issue_date = arg(1);
                b.set_document_receiving_advice_referenced_document(v);
            }
            "setDocumentDeliveryNoteReferencedDocument" => {
                let mut v = z::SetDocumentDeliveryNoteReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.issue_date = arg(1);
                b.set_document_delivery_note_referenced_document(v);
            }
            "addDocumentPaymentMean" => {
                let mut v = z::AddDocumentPaymentMeanInput::default();
                v.type_code = arg(0);
                v.information = arg(1);
                v.card_type = arg(2);
                v.card_id = arg(3);
                v.card_holder_name = arg(4);
                v.buyer_iban = arg(5);
                v.payee_iban = arg(6);
                v.payee_account_name = arg(7);
                v.payee_prop_id = arg(8);
                v.payee_bic = arg(9);
                b.add_document_payment_mean(v);
            }
            "addDocumentPaymentMeanToCreditTransfer" => {
                let mut v = z::AddDocumentPaymentMeanToCreditTransferInput::default();
                v.payee_iban = arg(0);
                v.payee_account_name = arg(1);
                v.payee_prop_id = arg(2);
                v.payee_bic = arg(3);
                v.payment_reference = arg(4);
                b.add_document_payment_mean_to_credit_transfer(v);
            }
            "addDocumentPaymentMeanToCreditTransferNonSepa" => {
                let mut v = z::AddDocumentPaymentMeanToCreditTransferNonSepaInput::default();
                v.payee_iban = arg(0);
                v.payee_account_name = arg(1);
                v.payee_prop_id = arg(2);
                v.payee_bic = arg(3);
                v.payment_reference = arg(4);
                b.add_document_payment_mean_to_credit_transfer_non_sepa(v);
            }
            "addDocumentPaymentMeanToDirectDebit" => {
                let mut v = z::AddDocumentPaymentMeanToDirectDebitInput::default();
                v.buyer_iban = arg(0);
                v.creditor_reference_id = arg(1);
                b.add_document_payment_mean_to_direct_debit(v);
            }
            "addDocumentPaymentMeanToDirectDebitNonSepa" => {
                let mut v = z::AddDocumentPaymentMeanToDirectDebitNonSepaInput::default();
                v.buyer_iban = arg(0);
                v.creditor_reference_id = arg(1);
                b.add_document_payment_mean_to_direct_debit_non_sepa(v);
            }
            "addDocumentPaymentMeanToPaymentCard" => {
                let mut v = z::AddDocumentPaymentMeanToPaymentCardInput::default();
                v.card_type = arg(0);
                v.card_id = arg(1);
                v.card_holder_name = arg(2);
                b.add_document_payment_mean_to_payment_card(v);
            }
            "addDocumentTax" => {
                let mut v = z::AddDocumentTaxInput::default();
                v.category_code = arg(0);
                v.type_code = arg(1);
                v.basis_amount = arg(2);
                v.calculated_amount = arg(3);
                v.rate_applicable_percent = arg(4);
                v.exemption_reason = arg(5);
                v.exemption_reason_code = arg(6);
                v.line_total_basis_amount = arg(7);
                v.allowance_charge_basis_amount = arg(8);
                v.tax_point_date = arg(9);
                v.due_date_type_code = arg(10);
                b.add_document_tax(v);
            }
            "addDocumentTaxSimple" => {
                let mut v = z::AddDocumentTaxSimpleInput::default();
                v.category_code = arg(0);
                v.type_code = arg(1);
                v.basis_amount = arg(2);
                v.calculated_amount = arg(3);
                v.rate_applicable_percent = arg(4);
                b.add_document_tax_simple(v);
            }
            "setDocumentBillingPeriod" => {
                let mut v = z::SetDocumentBillingPeriodInput::default();
                v.start_date = arg(0);
                v.end_date = arg(1);
                v.description = arg(2);
                b.set_document_billing_period(v);
            }
            "addDocumentAllowanceCharge" => {
                let mut v = z::AddDocumentAllowanceChargeInput::default();
                v.actual_amount = arg(0);
                v.is_charge = arg(1) == "true";
                v.tax_category_code = arg(2);
                v.tax_type_code = arg(3);
                v.rate_applicable_percent = arg(4);
                v.sequence = arg(5);
                v.calculation_percent = arg(6);
                v.basis_amount = arg(7);
                v.basis_quantity = arg(8);
                v.basis_quantity_unit_code = arg(9);
                v.reason_code = arg(10);
                v.reason = arg(11);
                b.add_document_allowance_charge(v);
            }
            "addDocumentPaymentTerm" => {
                let mut v = z::AddDocumentPaymentTermInput::default();
                v.description = arg(0);
                v.due_date = arg(1);
                v.direct_debit_mandate_id = arg(2);
                v.partial_payment_amount = arg(3);
                b.add_document_payment_term(v);
            }
            "addDiscountTermsToPaymentTerms" => {
                let mut v = z::AddDiscountTermsToPaymentTermsInput::default();
                v.calculation_percent = arg(0);
                v.basis_date_time = arg(1);
                v.basis_period_measure_value = arg(2);
                v.basis_period_measure_unit_code = arg(3);
                v.basis_amount = arg(4);
                v.actual_discount_amount = arg(5);
                b.add_discount_terms_to_payment_terms(v);
            }
            "addPenaltyTermsToPaymentTerms" => {
                let mut v = z::AddPenaltyTermsToPaymentTermsInput::default();
                v.calculation_percent = arg(0);
                v.basis_date_time = arg(1);
                v.basis_period_measure_value = arg(2);
                v.basis_period_measure_unit_code = arg(3);
                v.basis_amount = arg(4);
                v.actual_penalty_amount = arg(5);
                b.add_penalty_terms_to_payment_terms(v);
            }
            "addDocumentReceivableSpecifiedTradeAccountingAccount" => {
                let mut v = z::AddDocumentReceivableSpecifiedTradeAccountingAccountInput::default();
                v.id = arg(0);
                v.type_code = arg(1);
                b.add_document_receivable_specified_trade_accounting_account(v);
            }
            "initDocumentSummation" => {
                b.init_document_summation();
            }
            "setDocumentSummation" => {
                let mut v = z::SetDocumentSummationInput::default();
                v.grand_total_amount = arg(0);
                v.due_payable_amount = arg(1);
                v.line_total_amount = arg(2);
                v.charge_total_amount = arg(3);
                v.allowance_total_amount = arg(4);
                v.tax_basis_total_amount = arg(5);
                v.tax_total_amount = arg(6);
                v.rounding_amount = arg(7);
                v.total_prepaid_amount = arg(8);
                b.set_document_summation(v);
            }
            "addNewPosition" => {
                let mut v = z::AddNewPositionInput::default();
                v.lineid = arg(0);
                v.line_status_code = arg(1);
                v.line_status_reason_code = arg(2);
                b.add_new_position(v);
            }
            "addNewTextPosition" => {
                let mut v = z::AddNewTextPositionInput::default();
                v.lineid = arg(0);
                v.line_status_code = arg(1);
                v.line_status_reason_code = arg(2);
                b.add_new_text_position(v);
            }
            "setDocumentPositionNote" => {
                let mut v = z::SetDocumentPositionNoteInput::default();
                v.content = arg(0);
                v.content_code = arg(1);
                v.subject_code = arg(2);
                b.set_document_position_note(v);
            }
            "setDocumentPositionProductDetails" => {
                let mut v = z::SetDocumentPositionProductDetailsInput::default();
                v.name = arg(0);
                v.description = arg(1);
                v.seller_assigned_id = arg(2);
                v.buyer_assigned_id = arg(3);
                v.global_idtype = arg(4);
                v.global_id = arg(5);
                v.industry_assigned_id = arg(6);
                v.model_id = arg(7);
                v.batch_id = arg(8);
                v.brand_name = arg(9);
                v.model_name = arg(10);
                b.set_document_position_product_details(v);
            }
            "addDocumentPositionProductCharacteristic" => {
                let mut v = z::AddDocumentPositionProductCharacteristicInput::default();
                v.description = arg(0);
                v.value = arg(1);
                v.type_code = arg(2);
                v.value_measure = arg(3);
                v.value_measure_unit_code = arg(4);
                b.add_document_position_product_characteristic(v);
            }
            "addDocumentPositionProductClassification" => {
                let mut v = z::AddDocumentPositionProductClassificationInput::default();
                v.class_code = arg(0);
                v.class_name = arg(1);
                v.list_id = arg(2);
                v.list_version_id = arg(3);
                b.add_document_position_product_classification(v);
            }
            "addDocumentPositionReferencedProduct" => {
                let mut v = z::AddDocumentPositionReferencedProductInput::default();
                v.name = arg(0);
                v.description = arg(1);
                v.seller_assigned_id = arg(2);
                v.buyer_assigned_id = arg(3);
                v.global_id = arg(4);
                v.global_idtype = arg(5);
                v.unit_quantity = arg(6);
                v.unit_code = arg(7);
                v.industry_assigned_id = arg(8);
                b.add_document_position_referenced_product(v);
            }
            "setDocumentPositionProductOriginTradeCountry" => {
                b.set_document_position_product_origin_trade_country(arg(0));
            }
            "setDocumentPositionSellerOrderReferencedDocument" => {
                let mut v = z::SetDocumentPositionSellerOrderReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.line_id = arg(1);
                v.issue_date = arg(2);
                b.set_document_position_seller_order_referenced_document(v);
            }
            "setDocumentPositionBuyerOrderReferencedDocument" => {
                let mut v = z::SetDocumentPositionBuyerOrderReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.line_id = arg(1);
                v.issue_date = arg(2);
                b.set_document_position_buyer_order_referenced_document(v);
            }
            "setDocumentPositionQuotationReferencedDocument" => {
                let mut v = z::SetDocumentPositionQuotationReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.line_id = arg(1);
                v.issue_date = arg(2);
                b.set_document_position_quotation_referenced_document(v);
            }
            "setDocumentPositionContractReferencedDocument" => {
                let mut v = z::SetDocumentPositionContractReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.line_id = arg(1);
                v.issue_date = arg(2);
                b.set_document_position_contract_referenced_document(v);
            }
            "addDocumentPositionAdditionalReferencedDocument" => {
                let mut v = z::AddDocumentPositionAdditionalReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.type_code = arg(1);
                v.uri_id = arg(2);
                v.line_id = arg(3);
                v.name = arg(4);
                v.ref_type_code = arg(5);
                v.issue_date = arg(6);
                v.binary_data_filename = arg(7);
                b.add_document_position_additional_referenced_document(v);
            }
            "addDocumentPositionUltimateCustomerOrderReferencedDocument" => {
                let mut v = z::AddDocumentPositionUltimateCustomerOrderReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.line_id = arg(1);
                v.issue_date = arg(2);
                b.add_document_position_ultimate_customer_order_referenced_document(v);
            }
            "setDocumentPositionGrossPrice" => {
                let mut v = z::SetDocumentPositionGrossPriceInput::default();
                v.amount = arg(0);
                v.basis_quantity = arg(1);
                v.basis_quantity_unit_code = arg(2);
                b.set_document_position_gross_price(v);
            }
            "addDocumentPositionGrossPriceAllowanceCharge" => {
                let mut v = z::AddDocumentPositionGrossPriceAllowanceChargeInput::default();
                v.actual_amount = arg(0);
                v.is_charge = arg(1) == "true";
                v.calculation_percent = arg(2);
                v.basis_amount = arg(3);
                v.reason = arg(4);
                v.tax_type_code = arg(5);
                v.tax_category_code = arg(6);
                v.rate_applicable_percent = arg(7);
                v.sequence = arg(8);
                v.basis_quantity = arg(9);
                v.basis_quantity_unit_code = arg(10);
                v.reason_code = arg(11);
                b.add_document_position_gross_price_allowance_charge(v);
            }
            "setDocumentPositionNetPrice" => {
                let mut v = z::SetDocumentPositionNetPriceInput::default();
                v.amount = arg(0);
                v.basis_quantity = arg(1);
                v.basis_quantity_unit_code = arg(2);
                b.set_document_position_net_price(v);
            }
            "setDocumentPositionNetPriceTax" => {
                let mut v = z::SetDocumentPositionNetPriceTaxInput::default();
                v.category_code = arg(0);
                v.type_code = arg(1);
                v.rate_applicable_percent = arg(2);
                v.calculated_amount = arg(3);
                v.exemption_reason = arg(4);
                v.exemption_reason_code = arg(5);
                b.set_document_position_net_price_tax(v);
            }
            "setDocumentPositionQuantity" => {
                let mut v = z::SetDocumentPositionQuantityInput::default();
                v.billed_quantity = arg(0);
                v.billed_quantity_unit_code = arg(1);
                v.charge_free_quantity = arg(2);
                v.charge_free_quantity_unit_cpde = arg(3);
                v.package_quantity = arg(4);
                v.package_quantity_unit_code = arg(5);
                b.set_document_position_quantity(v);
            }
            "setDocumentPositionShipTo" => {
                let mut v = z::SetDocumentPositionShipToInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_position_ship_to(v);
            }
            "addDocumentPositionShipToGlobalId" => {
                let mut v = z::AddDocumentPositionShipToGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_position_ship_to_global_id(v);
            }
            "addDocumentPositionShipToTaxRegistration" => {
                let mut v = z::AddDocumentPositionShipToTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_position_ship_to_tax_registration(v);
            }
            "setDocumentPositionShipToAddress" => {
                let mut v = z::SetDocumentPositionShipToAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_position_ship_to_address(v);
            }
            "setDocumentPositionShipToLegalOrganisation" => {
                let mut v = z::SetDocumentPositionShipToLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_position_ship_to_legal_organisation(v);
            }
            "setDocumentPositionShipToContact" => {
                let mut v = z::SetDocumentPositionShipToContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_position_ship_to_contact(v);
            }
            "addDocumentPositionShipToContact" => {
                let mut v = z::AddDocumentPositionShipToContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_position_ship_to_contact(v);
            }
            "setDocumentPositionUltimateShipTo" => {
                let mut v = z::SetDocumentPositionUltimateShipToInput::default();
                v.name = arg(0);
                v.id = arg(1);
                v.description = arg(2);
                b.set_document_position_ultimate_ship_to(v);
            }
            "addDocumentPositionUltimateShipToGlobalId" => {
                let mut v = z::AddDocumentPositionUltimateShipToGlobalIdInput::default();
                v.global_id = arg(0);
                v.global_idtype = arg(1);
                b.add_document_position_ultimate_ship_to_global_id(v);
            }
            "addDocumentPositionUltimateShipToTaxRegistration" => {
                let mut v = z::AddDocumentPositionUltimateShipToTaxRegistrationInput::default();
                v.tax_reg_type = arg(0);
                v.tax_reg_id = arg(1);
                b.add_document_position_ultimate_ship_to_tax_registration(v);
            }
            "setDocumentPositionUltimateShipToAddress" => {
                let mut v = z::SetDocumentPositionUltimateShipToAddressInput::default();
                v.line_one = arg(0);
                v.line_two = arg(1);
                v.line_three = arg(2);
                v.post_code = arg(3);
                v.city = arg(4);
                v.country = arg(5);
                v.sub_division = arg(6);
                b.set_document_position_ultimate_ship_to_address(v);
            }
            "setDocumentPositionUltimateShipToLegalOrganisation" => {
                let mut v = z::SetDocumentPositionUltimateShipToLegalOrganisationInput::default();
                v.legal_org_id = arg(0);
                v.legal_org_type = arg(1);
                v.legal_org_name = arg(2);
                b.set_document_position_ultimate_ship_to_legal_organisation(v);
            }
            "setDocumentPositionUltimateShipToContact" => {
                let mut v = z::SetDocumentPositionUltimateShipToContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.set_document_position_ultimate_ship_to_contact(v);
            }
            "addDocumentPositionUltimateShipToContact" => {
                let mut v = z::AddDocumentPositionUltimateShipToContactInput::default();
                v.contact_person_name = arg(0);
                v.contact_department_name = arg(1);
                v.contact_phone_no = arg(2);
                v.contact_fax_no = arg(3);
                v.contact_email_address = arg(4);
                b.add_document_position_ultimate_ship_to_contact(v);
            }
            "setDocumentPositionSupplyChainEvent" => {
                b.set_document_position_supply_chain_event(arg(0));
            }
            "setDocumentPositionDespatchAdviceReferencedDocument" => {
                let mut v = z::SetDocumentPositionDespatchAdviceReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.line_id = arg(1);
                v.issue_date = arg(2);
                b.set_document_position_despatch_advice_referenced_document(v);
            }
            "setDocumentPositionReceivingAdviceReferencedDocument" => {
                let mut v = z::SetDocumentPositionReceivingAdviceReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.line_id = arg(1);
                v.issue_date = arg(2);
                b.set_document_position_receiving_advice_referenced_document(v);
            }
            "setDocumentPositionDeliveryNoteReferencedDocument" => {
                let mut v = z::SetDocumentPositionDeliveryNoteReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.line_id = arg(1);
                v.issue_date = arg(2);
                b.set_document_position_delivery_note_referenced_document(v);
            }
            "addDocumentPositionTax" => {
                let mut v = z::AddDocumentPositionTaxInput::default();
                v.category_code = arg(0);
                v.type_code = arg(1);
                v.rate_applicable_percent = arg(2);
                v.calculated_amount = arg(3);
                v.exemption_reason = arg(4);
                v.exemption_reason_code = arg(5);
                b.add_document_position_tax(v);
            }
            "setDocumentPositionBillingPeriod" => {
                let mut v = z::SetDocumentPositionBillingPeriodInput::default();
                v.start_date = arg(0);
                v.end_date = arg(1);
                b.set_document_position_billing_period(v);
            }
            "addDocumentPositionAllowanceCharge" => {
                let mut v = z::AddDocumentPositionAllowanceChargeInput::default();
                v.actual_amount = arg(0);
                v.is_charge = arg(1) == "true";
                v.calculation_percent = arg(2);
                v.basis_amount = arg(3);
                v.reason_code = arg(4);
                v.reason = arg(5);
                b.add_document_position_allowance_charge(v);
            }
            "setDocumentPositionLineSummation" => {
                b.set_document_position_line_summation(arg(0));
            }
            "setDocumentPositionLineSummationExt" => {
                let mut v = z::SetDocumentPositionLineSummationExtInput::default();
                v.line_total_amount = arg(0);
                v.charge_total_amount = arg(1);
                v.allowance_total_amount = arg(2);
                v.tax_total_amount = arg(3);
                v.grand_total_amount = arg(4);
                v.total_allowance_charge_amount = arg(5);
                b.set_document_position_line_summation_ext(v);
            }
            "addDocumentPositionInvoiceReferencedDocument" => {
                let mut v = z::AddDocumentPositionInvoiceReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.lineid = arg(1);
                v.type_code = arg(2);
                v.issue_date = arg(3);
                b.add_document_position_invoice_referenced_document(v);
            }
            "addDocumentPositionAdditionalReferencedDocumentObj" => {
                let mut v = z::AddDocumentPositionAdditionalReferencedDocumentObjInput::default();
                v.issuer_assigned_id = arg(0);
                v.type_code = arg(1);
                v.ref_type_code = arg(2);
                b.add_document_position_additional_referenced_document_obj(v);
            }
            "addDocumentPositionAdditionalReferencedObjDocument" => {
                let mut v = z::AddDocumentPositionAdditionalReferencedObjDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.type_code = arg(1);
                v.ref_type_code = arg(2);
                b.add_document_position_additional_referenced_obj_document(v);
            }
            "addDocumentPositionReceivableSpecifiedTradeAccountingAccount" => {
                let mut v = z::AddDocumentPositionReceivableSpecifiedTradeAccountingAccountInput::default();
                v.id = arg(0);
                v.type_code = arg(1);
                b.add_document_position_receivable_specified_trade_accounting_account(v);
            }

            "addDocumentAdditionalReferencedDocument" => {
                let mut v = z::AddDocumentAdditionalReferencedDocumentInput::default();
                v.issuer_assigned_id = arg(0);
                v.type_code = arg(1);
                v.uri_id = arg(2);
                v.name = arg(3);
                v.ref_type_code = arg(4);
                v.issue_date = arg(5);
                v.binary_data_filename = arg(6);
                v.base64_encoded_data = arg(7);
                b.add_document_additional_referenced_document(v);
            }
            "addDocumentInvoiceSupportingDocumentWithBase64Data" => {
                let mut v = z::AddDocumentInvoiceSupportingDocumentWithBase64DataInput::default();
                v.issuer_assigned_id = arg(0);
                v.attachment_filename = arg(1);
                v.base64_encoded_data = arg(2);
                v.name = arg(3);
                b.add_document_invoice_supporting_document_with_base64_data(v);
            }
            "addDocumentPaymentTermXRechnung" => {
                b.add_document_payment_term_xrechnung(arg(0), arg(4), arg(5), &[]);
            }
            "addDocumentLogisticsServiceCharge" => {
                b.add_document_logistics_service_charge(arg(0), arg(1), &[]);
            }
            _ => panic!(),
        }
    }
    b.xml()
}
