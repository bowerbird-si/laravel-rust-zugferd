//! Compare every document getter and all getters on each line with PHP.
use laravel_rust_zugferd::Document;
use serde_json::{Value, json};
fn snapshot(d: &Document) -> Value {
    let mut a = json!({});
    {
        let x = d.get_document_information();
        a["getDocumentInformation"] = json!({"DocumentNo":x.document_no,"DocumentTypeCode":x.document_type_code,"DocumentDate":x.document_date,"InvoiceCurrency":x.invoice_currency,"TaxCurrency":x.tax_currency,"DocumentName":x.document_name,"DocumentLanguage":x.document_language,"EffectiveSpecifiedPeriod":x.effective_specified_period});
    }
    {
        let x = d.get_document_business_process();
        a["getDocumentBusinessProcess"] = json!({"BusinessProcess":x.business_process});
    }
    {
        let x = d.get_document_foreign_currency();
        a["getDocumentForeignCurrency"] = json!({"ForeignCurrencyCode":x.foreign_currency_code,"ForeignTaxAmount":x.foreign_tax_amount,"ExchangeRate":x.exchange_rate});
    }
    {
        let x = d.get_document_general_payment_information();
        a["getDocumentGeneralPaymentInformation"] =
            json!({"CreditorReferenceID":x.creditor_reference_id,"PaymentReference":x.payment_reference});
    }
    {
        let x = d.get_document_buyer_reference();
        a["getDocumentBuyerReference"] = json!({"BuyerReference":x.buyer_reference});
    }
    {
        let x = d.get_document_routing_id();
        a["getDocumentRoutingId"] = json!({"RoutingId":x.routing_id});
    }
    {
        let x = d.get_is_document_copy();
        a["getIsDocumentCopy"] = json!({"CopyIndicator":x.copy_indicator});
    }
    {
        let x = d.get_is_test_document();
        a["getIsTestDocument"] = json!({"TestDocumentIndicator":x.test_document_indicator});
    }
    a["getDocumentNotes"] = Value::Array(
        d.get_document_notes()
            .into_iter()
            .map(|x| json!({"Contentcode":x.contentcode,"Subjectcode":x.subjectcode,"Content":x.content}))
            .collect(),
    );
    {
        let x = d.get_document_seller();
        a["getDocumentSeller"] = json!({"Name":x.name,"Id":x.id,"Description":x.description});
    }
    a["getDocumentSellerGlobalId"] = Value::Array(
        d.get_document_seller_global_id()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    a["getDocumentSellerTaxRegistration"] = Value::Array(
        d.get_document_seller_tax_registration()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    {
        let x = d.get_document_seller_address();
        a["getDocumentSellerAddress"] = json!({"LineOne":x.line_one,"LineTwo":x.line_two,"LineThree":x.line_three,"PostCode":x.post_code,"City":x.city,"Country":x.country,"SubDivision":x.sub_division});
    }
    {
        let x = d.get_document_seller_legal_organisation();
        a["getDocumentSellerLegalOrganisation"] = json!({"LegalOrgId":x.legal_org_id,"LegalOrgType":x.legal_org_type,"LegalOrgName":x.legal_org_name});
    }
    a["getDocumentSellerContact"]=Value::Array(d.get_document_seller_contact().into_iter().map(|x|json!({"ContactPersonname":x.contact_personname,"ContactDepartmentname":x.contact_departmentname,"ContactPhoneNo":x.contact_phone_no,"ContactFaxNo":x.contact_fax_no,"ContactEmailAddress":x.contact_email_address})).collect());
    {
        let x = d.get_document_seller_communication();
        a["getDocumentSellerCommunication"] = json!({"UriScheme":x.uri_scheme,"Uri":x.uri});
    }
    {
        let x = d.get_document_buyer();
        a["getDocumentBuyer"] = json!({"Name":x.name,"Id":x.id,"Description":x.description});
    }
    a["getDocumentBuyerGlobalId"] = Value::Array(
        d.get_document_buyer_global_id()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    a["getDocumentBuyerTaxRegistration"] = Value::Array(
        d.get_document_buyer_tax_registration()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    {
        let x = d.get_document_buyer_address();
        a["getDocumentBuyerAddress"] = json!({"LineOne":x.line_one,"LineTwo":x.line_two,"LineThree":x.line_three,"PostCode":x.post_code,"City":x.city,"Country":x.country,"SubDivision":x.sub_division});
    }
    {
        let x = d.get_document_buyer_legal_organisation();
        a["getDocumentBuyerLegalOrganisation"] = json!({"LegalOrgId":x.legal_org_id,"LegalOrgType":x.legal_org_type,"LegalOrgName":x.legal_org_name});
    }
    a["getDocumentBuyerContact"]=Value::Array(d.get_document_buyer_contact().into_iter().map(|x|json!({"ContactPersonName":x.contact_person_name,"ContactDepartmentName":x.contact_department_name,"ContactPhoneNo":x.contact_phone_no,"ContactFaxNo":x.contact_fax_no,"ContactEmailAddress":x.contact_email_address})).collect());
    {
        let x = d.get_document_buyer_communication();
        a["getDocumentBuyerCommunication"] = json!({"UriScheme":x.uri_scheme,"Uri":x.uri});
    }
    {
        let x = d.get_document_seller_tax_representative();
        a["getDocumentSellerTaxRepresentative"] =
            json!({"Name":x.name,"Id":x.id,"Description":x.description});
    }
    a["getDocumentSellerTaxRepresentativeGlobalId"] = Value::Array(
        d.get_document_seller_tax_representative_global_id()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    a["getDocumentSellerTaxRepresentativeTaxRegistration"] = Value::Array(
        d.get_document_seller_tax_representative_tax_registration()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    {
        let x = d.get_document_seller_tax_representative_address();
        a["getDocumentSellerTaxRepresentativeAddress"] = json!({"LineOne":x.line_one,"LineTwo":x.line_two,"LineThree":x.line_three,"PostCode":x.post_code,"City":x.city,"Country":x.country,"SubDivision":x.sub_division});
    }
    {
        let x = d.get_document_seller_tax_representative_legal_organisation();
        a["getDocumentSellerTaxRepresentativeLegalOrganisation"] = json!({"LegalOrgId":x.legal_org_id,"LegalOrgType":x.legal_org_type,"LegalOrgName":x.legal_org_name});
    }
    a["getDocumentSellerTaxRepresentativeContact"]=Value::Array(d.get_document_seller_tax_representative_contact().into_iter().map(|x|json!({"ContactPersonName":x.contact_person_name,"ContactDepartmentName":x.contact_department_name,"ContactPhoneNo":x.contact_phone_no,"ContactFaxNo":x.contact_fax_no,"ContactEmailAddress":x.contact_email_address})).collect());
    {
        let x = d.get_document_buyer_tax_representative();
        a["getDocumentBuyerTaxRepresentative"] = json!({"Name":x.name,"Id":x.id,"Description":x.description});
    }
    a["getDocumentBuyerTaxRepresentativeGlobalId"] = Value::Array(
        d.get_document_buyer_tax_representative_global_id()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    a["getDocumentBuyerTaxRepresentativeTaxRegistration"] = Value::Array(
        d.get_document_buyer_tax_representative_tax_registration()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    {
        let x = d.get_document_buyer_tax_representative_address();
        a["getDocumentBuyerTaxRepresentativeAddress"] = json!({"LineOne":x.line_one,"LineTwo":x.line_two,"LineThree":x.line_three,"PostCode":x.post_code,"City":x.city,"Country":x.country,"SubDivision":x.sub_division});
    }
    {
        let x = d.get_document_buyer_tax_representative_legal_organisation();
        a["getDocumentBuyerTaxRepresentativeLegalOrganisation"] = json!({"LegalOrgId":x.legal_org_id,"LegalOrgType":x.legal_org_type,"LegalOrgName":x.legal_org_name});
    }
    a["getDocumentBuyerTaxRepresentativeContact"]=Value::Array(d.get_document_buyer_tax_representative_contact().into_iter().map(|x|json!({"ContactPersonName":x.contact_person_name,"ContactDepartmentName":x.contact_department_name,"ContactPhoneNo":x.contact_phone_no,"ContactFaxNo":x.contact_fax_no,"ContactEmailAddress":x.contact_email_address})).collect());
    {
        let x = d.get_document_product_end_user();
        a["getDocumentProductEndUser"] = json!({"Name":x.name,"Id":x.id,"Description":x.description});
    }
    a["getDocumentProductEndUserGlobalId"] = Value::Array(
        d.get_document_product_end_user_global_id()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    a["getDocumentProductEndUserTaxRegistration"] = Value::Array(
        d.get_document_product_end_user_tax_registration()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    {
        let x = d.get_document_product_end_user_address();
        a["getDocumentProductEndUserAddress"] = json!({"LineOne":x.line_one,"LineTwo":x.line_two,"LineThree":x.line_three,"PostCode":x.post_code,"City":x.city,"Country":x.country,"SubDivision":x.sub_division});
    }
    {
        let x = d.get_document_product_end_user_legal_organisation();
        a["getDocumentProductEndUserLegalOrganisation"] = json!({"LegalOrgId":x.legal_org_id,"LegalOrgType":x.legal_org_type,"LegalOrgName":x.legal_org_name});
    }
    a["getDocumentProductEndUserContact"]=Value::Array(d.get_document_product_end_user_contact().into_iter().map(|x|json!({"ContactPersonName":x.contact_person_name,"ContactDepartmentName":x.contact_department_name,"ContactPhoneNo":x.contact_phone_no,"ContactFaxNo":x.contact_fax_no,"ContactEmailAddress":x.contact_email_address})).collect());
    {
        let x = d.get_document_ship_to();
        a["getDocumentShipTo"] = json!({"Name":x.name,"Id":x.id,"Description":x.description});
    }
    a["getDocumentShipToGlobalId"] = Value::Array(
        d.get_document_ship_to_global_id()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    a["getDocumentShipToTaxRegistration"] = Value::Array(
        d.get_document_ship_to_tax_registration()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    {
        let x = d.get_document_ship_to_address();
        a["getDocumentShipToAddress"] = json!({"LineOne":x.line_one,"LineTwo":x.line_two,"LineThree":x.line_three,"PostCode":x.post_code,"City":x.city,"Country":x.country,"SubDivision":x.sub_division});
    }
    {
        let x = d.get_document_ship_to_legal_organisation();
        a["getDocumentShipToLegalOrganisation"] = json!({"LegalOrgid":x.legal_orgid,"LegalOrgType":x.legal_org_type,"LegalOrgName":x.legal_org_name});
    }
    a["getDocumentShipToContact"]=Value::Array(d.get_document_ship_to_contact().into_iter().map(|x|json!({"ContactPersonName":x.contact_person_name,"ContactDepartmentName":x.contact_department_name,"ContactPhoneNo":x.contact_phone_no,"ContactFaxNo":x.contact_fax_no,"ContactEmailAddress":x.contact_email_address})).collect());
    {
        let x = d.get_document_ultimate_ship_to();
        a["getDocumentUltimateShipTo"] = json!({"Name":x.name,"Id":x.id,"Description":x.description});
    }
    a["getDocumentUltimateShipToGlobalId"] = Value::Array(
        d.get_document_ultimate_ship_to_global_id()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    a["getDocumentUltimateShipToTaxRegistration"] = Value::Array(
        d.get_document_ultimate_ship_to_tax_registration()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    {
        let x = d.get_document_ultimate_ship_to_address();
        a["getDocumentUltimateShipToAddress"] = json!({"LineOne":x.line_one,"LineTwo":x.line_two,"LineThree":x.line_three,"PostCode":x.post_code,"City":x.city,"Country":x.country,"SubDivision":x.sub_division});
    }
    {
        let x = d.get_document_ultimate_ship_to_legal_organisation();
        a["getDocumentUltimateShipToLegalOrganisation"] = json!({"LegalOrgId":x.legal_org_id,"LegalOrgType":x.legal_org_type,"LegalOrgName":x.legal_org_name});
    }
    a["getDocumentUltimateShipToContact"]=Value::Array(d.get_document_ultimate_ship_to_contact().into_iter().map(|x|json!({"ContactPersonName":x.contact_person_name,"ContactDepartmentName":x.contact_department_name,"ContactPhoneNo":x.contact_phone_no,"ContactFaxNo":x.contact_fax_no,"ContactEmailAddress":x.contact_email_address})).collect());
    {
        let x = d.get_document_ship_from();
        a["getDocumentShipFrom"] = json!({"Name":x.name,"Id":x.id,"Description":x.description});
    }
    a["getDocumentShipFromGlobalId"] = Value::Array(
        d.get_document_ship_from_global_id()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    a["getDocumentShipFromTaxRegistration"] = Value::Array(
        d.get_document_ship_from_tax_registration()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    {
        let x = d.get_document_ship_from_address();
        a["getDocumentShipFromAddress"] = json!({"LineOne":x.line_one,"LineTwo":x.line_two,"LineThree":x.line_three,"PostCode":x.post_code,"City":x.city,"Country":x.country,"SubDivision":x.sub_division});
    }
    {
        let x = d.get_document_ship_from_legal_organisation();
        a["getDocumentShipFromLegalOrganisation"] = json!({"LegalOrgId":x.legal_org_id,"LegalOrgType":x.legal_org_type,"LegalOrgName":x.legal_org_name});
    }
    a["getDocumentShipFromContact"]=Value::Array(d.get_document_ship_from_contact().into_iter().map(|x|json!({"ContactPersonName":x.contact_person_name,"ContactDepartmentName":x.contact_department_name,"ContactPhoneNo":x.contact_phone_no,"ContactFaxNo":x.contact_fax_no,"ContactEmailAddress":x.contact_email_address})).collect());
    {
        let x = d.get_document_invoicer();
        a["getDocumentInvoicer"] = json!({"Name":x.name,"Id":x.id,"Description":x.description});
    }
    a["getDocumentInvoicerGlobalId"] = Value::Array(
        d.get_document_invoicer_global_id()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    a["getDocumentInvoicerTaxRegistration"] = Value::Array(
        d.get_document_invoicer_tax_registration()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    {
        let x = d.get_document_invoicer_address();
        a["getDocumentInvoicerAddress"] = json!({"LineOne":x.line_one,"LineTwo":x.line_two,"LineThree":x.line_three,"PostCode":x.post_code,"City":x.city,"Country":x.country,"SubDivision":x.sub_division});
    }
    {
        let x = d.get_document_invoicer_legal_organisation();
        a["getDocumentInvoicerLegalOrganisation"] = json!({"LegalOrgId":x.legal_org_id,"LegalOrgType":x.legal_org_type,"LegalOrgName":x.legal_org_name});
    }
    a["getDocumentInvoicerContact"]=Value::Array(d.get_document_invoicer_contact().into_iter().map(|x|json!({"ContactPersonName":x.contact_person_name,"ContactDepartmentName":x.contact_department_name,"ContactPhoneNo":x.contact_phone_no,"ContactFaxNo":x.contact_fax_no,"ContactEmailAddress":x.contact_email_address})).collect());
    {
        let x = d.get_document_invoicee();
        a["getDocumentInvoicee"] = json!({"Name":x.name,"Id":x.id,"Description":x.description});
    }
    a["getDocumentInvoiceeGlobalId"] = Value::Array(
        d.get_document_invoicee_global_id()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    a["getDocumentInvoiceeTaxRegistration"] = Value::Array(
        d.get_document_invoicee_tax_registration()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    {
        let x = d.get_document_invoicee_address();
        a["getDocumentInvoiceeAddress"] = json!({"LineOne":x.line_one,"LineTwo":x.line_two,"LineThree":x.line_three,"PostCode":x.post_code,"City":x.city,"Country":x.country,"SubDivision":x.sub_division});
    }
    {
        let x = d.get_document_invoicee_legal_organisation();
        a["getDocumentInvoiceeLegalOrganisation"] = json!({"LegalOrgId":x.legal_org_id,"LegalOrgType":x.legal_org_type,"LegalOrgName":x.legal_org_name});
    }
    a["getDocumentInvoiceeContact"]=Value::Array(d.get_document_invoicee_contact().into_iter().map(|x|json!({"ContactPersonName":x.contact_person_name,"ContactDepartmentName":x.contact_department_name,"ContactPhoneNo":x.contact_phone_no,"ContactFaxNo":x.contact_fax_no,"ContactEmailAddress":x.contact_email_address})).collect());
    {
        let x = d.get_document_payee();
        a["getDocumentPayee"] = json!({"Name":x.name,"Id":x.id,"Description":x.description});
    }
    a["getDocumentPayeeGlobalId"] = Value::Array(
        d.get_document_payee_global_id()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    a["getDocumentPayeeTaxRegistration"] = Value::Array(
        d.get_document_payee_tax_registration()
            .into_iter()
            .map(|x| json!({"SchemeID":x.scheme_id,"Identifier":x.identifier}))
            .collect(),
    );
    {
        let x = d.get_document_payee_address();
        a["getDocumentPayeeAddress"] = json!({"LineOne":x.line_one,"LineTwo":x.line_two,"LineThree":x.line_three,"PostCode":x.post_code,"City":x.city,"Country":x.country,"SubDivision":x.sub_division});
    }
    {
        let x = d.get_document_payee_legal_organisation();
        a["getDocumentPayeeLegalOrganisation"] = json!({"LegalOrgId":x.legal_org_id,"LegalOrgType":x.legal_org_type,"LegalOrgName":x.legal_org_name});
    }
    a["getDocumentPayeeContact"]=Value::Array(d.get_document_payee_contact().into_iter().map(|x|json!({"ContactPersonName":x.contact_person_name,"ContactDepartmentName":x.contact_department_name,"ContactPhoneNo":x.contact_phone_no,"ContactFaxNo":x.contact_fax_no,"ContactEmailAddress":x.contact_email_address})).collect());
    {
        let x = d.get_document_delivery_terms();
        a["getDocumentDeliveryTerms"] = json!({"Code":x.code});
    }
    {
        let x = d.get_document_seller_order_referenced_document();
        a["getDocumentSellerOrderReferencedDocument"] =
            json!({"IssuerAssignedId":x.issuer_assigned_id,"IssueDate":x.issue_date});
    }
    {
        let x = d.get_document_buyer_order_referenced_document();
        a["getDocumentBuyerOrderReferencedDocument"] =
            json!({"IssuerAssignedId":x.issuer_assigned_id,"IssueDate":x.issue_date});
    }
    {
        let x = d.get_document_quotation_referenced_document();
        a["getDocumentQuotationReferencedDocument"] =
            json!({"IssuerAssignedId":x.issuer_assigned_id,"IssueDate":x.issue_date});
    }
    {
        let x = d.get_document_contract_referenced_document();
        a["getDocumentContractReferencedDocument"] =
            json!({"IssuerAssignedId":x.issuer_assigned_id,"IssueDate":x.issue_date});
    }
    a["getDocumentAdditionalReferencedDocument"]=Value::Array(d.get_document_additional_referenced_document().into_iter().map(|x|json!({"IssuerAssignedId":x.issuer_assigned_id,"TypeCode":x.type_code,"UriId":x.uri_id,"Name":x.name,"RefTypeCode":x.ref_type_code,"IssueDate":x.issue_date,"BinaryMimeCode":x.binary_mime_code,"BinaryFilename":x.binary_filename,"Base64Data":x.base64_data})).collect());
    a["getDocumentAdditionalReferencedDocuments"]=Value::Array(d.get_document_additional_referenced_documents().into_iter().map(|x|json!({"IssuerAssignedID":x.issuer_assigned_id,"URIID":x.uriid,"LineID":x.line_id,"TypeCode":x.type_code,"ReferenceTypeCode":x.reference_type_code,"FormattedIssueDateTime":x.formatted_issue_date_time})).collect());
    a["getDocumentInvoiceReferencedDocument"]=Value::Array(d.get_document_invoice_referenced_document().into_iter().map(|x|json!({"IssuerAssignedId":x.issuer_assigned_id,"TypeCode":x.type_code,"IssueDate":x.issue_date})).collect());
    a["getDocumentInvoiceReferencedDocuments"]=Value::Array(d.get_document_invoice_referenced_documents().into_iter().map(|x|json!({"IssuerAssignedID":x.issuer_assigned_id,"TypeCode":x.type_code,"FormattedIssueDateTime":x.formatted_issue_date_time})).collect());
    {
        let x = d.get_document_procuring_project();
        a["getDocumentProcuringProject"] = json!({"Id":x.id,"Name":x.name});
    }
    a["getDocumentUltimateCustomerOrderReferencedDocument"] = Value::Array(
        d.get_document_ultimate_customer_order_referenced_document()
            .into_iter()
            .map(|x| json!({"IssuerAssignedId":x.issuer_assigned_id,"IssueDate":x.issue_date}))
            .collect(),
    );
    a["getDocumentUltimateCustomerOrderReferencedDocuments"] = Value::Array(
        d.get_document_ultimate_customer_order_referenced_documents()
            .into_iter()
            .map(|x| json!({"IssuerAssignedId":x.issuer_assigned_id,"IssueDate":x.issue_date}))
            .collect(),
    );
    {
        let x = d.get_document_supply_chain_event();
        a["getDocumentSupplyChainEvent"] = json!({"Date":x.date});
    }
    {
        let x = d.get_document_despatch_advice_referenced_document();
        a["getDocumentDespatchAdviceReferencedDocument"] =
            json!({"IssuerAssignedId":x.issuer_assigned_id,"IssueDate":x.issue_date});
    }
    {
        let x = d.get_document_receiving_advice_referenced_document();
        a["getDocumentReceivingAdviceReferencedDocument"] =
            json!({"IssuerAssignedId":x.issuer_assigned_id,"IssueDate":x.issue_date});
    }
    {
        let x = d.get_document_delivery_note_referenced_document();
        a["getDocumentDeliveryNoteReferencedDocument"] =
            json!({"IssuerAssignedId":x.issuer_assigned_id,"IssueDate":x.issue_date});
    }
    a["getDocumentPaymentMeans"]=Value::Array(d.get_document_payment_means().into_iter().map(|x|json!({"TypeCode":x.type_code,"Information":x.information,"CardType":x.card_type,"CardId":x.card_id,"CardHolderName":x.card_holder_name,"BuyerIban":x.buyer_iban,"PayeeIban":x.payee_iban,"PayeeAccountName":x.payee_account_name,"PayeePropId":x.payee_prop_id,"PayeeBic":x.payee_bic})).collect());
    a["getDocumentTax"]=Value::Array(d.get_document_tax().into_iter().map(|x|json!({"CategoryCode":x.category_code,"TypeCode":x.type_code,"BasisAmount":x.basis_amount,"CalculatedAmount":x.calculated_amount,"RateApplicablePercent":x.rate_applicable_percent,"ExemptionReason":x.exemption_reason,"ExemptionReasonCode":x.exemption_reason_code,"LineTotalBasisAmount":x.line_total_basis_amount,"AllowanceChargeBasisAmount":x.allowance_charge_basis_amount,"TaxPointDate":x.tax_point_date,"DueDateTypeCode":x.due_date_type_code})).collect());
    {
        let x = d.get_document_billing_period();
        a["getDocumentBillingPeriod"] = json!({"StartDate":x.start_date,"EndDate":x.end_date});
    }
    a["getDocumentAllowanceCharges"]=Value::Array(d.get_document_allowance_charges().into_iter().map(|x|json!({"Chargeindicator":x.chargeindicator,"Sequencenumeric":x.sequencenumeric,"Calculationpercent":x.calculationpercent,"Basisamount":x.basisamount,"Basisquantity":x.basisquantity,"ActualAmount":x.actual_amount,"Reasoncode":x.reasoncode,"Reason":x.reason,"Taxcalculatedamount":x.taxcalculatedamount,"Taxtypecode":x.taxtypecode,"Taxexemptionreason":x.taxexemptionreason,"Taxbasisamount":x.taxbasisamount,"Taxlinetotalbasisamount":x.taxlinetotalbasisamount,"Taxallowancechargebasisamount":x.taxallowancechargebasisamount,"Taxcategorycode":x.taxcategorycode,"Taxexemptionreasoncode":x.taxexemptionreasoncode,"Taxduedatetypecode":x.taxduedatetypecode,"Taxrateapplicablepercent":x.taxrateapplicablepercent,"TaxPointDate":x.tax_point_date})).collect());
    a["getDocumentAllowanceCharge"]=Value::Array(d.get_document_allowance_charge().into_iter().map(|x|json!({"ActualAmount":x.actual_amount,"IsCharge":x.is_charge,"TaxCategoryCode":x.tax_category_code,"TaxTypeCode":x.tax_type_code,"RateApplicablePercent":x.rate_applicable_percent,"Sequence":x.sequence,"CalculationPercent":x.calculation_percent,"BasisAmount":x.basis_amount,"BasisQuantity":x.basis_quantity,"BasisQuantityUnitCode":x.basis_quantity_unit_code,"ReasonCode":x.reason_code,"Reason":x.reason})).collect());
    a["getDocumentLogisticsServiceCharge"]=Value::Array(d.get_document_logistics_service_charge().into_iter().map(|x|json!({"Description":x.description,"AppliedAmount":x.applied_amount,"TaxTypeCodes":x.tax_type_codes,"TaxCategoryCodes":x.tax_category_codes,"RateApplicablePercents":x.rate_applicable_percents})).collect());
    a["getDocumentPaymentTerms"]=Value::Array(d.get_document_payment_terms().into_iter().map(|x|json!({"Description":x.description,"Directdebitmandateid":x.directdebitmandateid,"Partialpaymentamount":x.partialpaymentamount,"DueDate":x.due_date})).collect());
    a["getDocumentPaymentTerm"]=Value::Array(d.get_document_payment_term().into_iter().map(|x|json!({"Description":x.description,"DueDate":x.due_date,"DirectDebitMandateID":x.direct_debit_mandate_id})).collect());
    a["getDiscountTermsFromPaymentTerm"]=Value::Array(d.get_discount_terms_from_payment_term().into_iter().map(|x|json!({"CalculationPercent":x.calculation_percent,"BasisDateTime":x.basis_date_time,"BasisPeriodMeasureValue":x.basis_period_measure_value,"BasisPeriodMeasureUnitCode":x.basis_period_measure_unit_code,"BasisAmount":x.basis_amount,"ActualDiscountAmount":x.actual_discount_amount})).collect());
    a["getPenaltyTermsFromPaymentTerm"]=Value::Array(d.get_penalty_terms_from_payment_term().into_iter().map(|x|json!({"CalculationPercent":x.calculation_percent,"BasisDateTime":x.basis_date_time,"BasisPeriodMeasureValue":x.basis_period_measure_value,"BasisPeriodMeasureUnitCode":x.basis_period_measure_unit_code,"BasisAmount":x.basis_amount,"ActualPenaltyAmount":x.actual_penalty_amount})).collect());
    a["getDocumentReceivableSpecifiedTradeAccountingAccount"] = Value::Array(
        d.get_document_receivable_specified_trade_accounting_account()
            .into_iter()
            .map(|x| json!({"Id":x.id,"TypeCode":x.type_code}))
            .collect(),
    );
    {
        let x = d.get_document_summation();
        a["getDocumentSummation"] = json!({"GrandTotalAmount":x.grand_total_amount,"DuePayableAmount":x.due_payable_amount,"LineTotalAmount":x.line_total_amount,"ChargeTotalAmount":x.charge_total_amount,"AllowanceTotalAmount":x.allowance_total_amount,"TaxBasisTotalAmount":x.tax_basis_total_amount,"TaxTotalAmount":x.tax_total_amount,"RoundingAmount":x.rounding_amount,"TotalPrepaidAmount":x.total_prepaid_amount});
    }
    let mut lines = Vec::new();
    for line in d.lines() {
        let mut b = json!({});
        {
            let x = line.get_document_position_generals();
            b["getDocumentPositionGenerals"] = json!({"LineId":x.line_id,"LineStatusCode":x.line_status_code,"LineStatusReasonCode":x.line_status_reason_code});
        }
        b["getDocumentPositionNote"]=Value::Array(line.get_document_position_note().into_iter().map(|x|json!({"Content":x.content,"ContentCode":x.content_code,"SubjectCode":x.subject_code})).collect());
        {
            let x = line.get_document_position_product_details();
            b["getDocumentPositionProductDetails"] = json!({"Name":x.name,"Description":x.description,"SellerAssignedID":x.seller_assigned_id,"BuyerAssignedID":x.buyer_assigned_id,"GlobalIDType":x.global_idtype,"GlobalID":x.global_id});
        }
        {
            let x = line.get_document_position_product_details_ext();
            b["getDocumentPositionProductDetailsExt"] = json!({"Name":x.name,"Description":x.description,"SellerAssignedID":x.seller_assigned_id,"BuyerAssignedID":x.buyer_assigned_id,"GlobalIDType":x.global_idtype,"GlobalID":x.global_id,"IndustryAssignedID":x.industry_assigned_id,"ModelID":x.model_id,"BatchID":x.batch_id,"BrandName":x.brand_name,"ModelName":x.model_name});
        }
        b["getDocumentPositionProductCharacteristic"]=Value::Array(line.get_document_position_product_characteristic().into_iter().map(|x|json!({"Description":x.description,"Value":x.value,"TypeCode":x.type_code,"ValueMeasure":x.value_measure,"ValueMeasureUnitCode":x.value_measure_unit_code})).collect());
        b["getDocumentPositionProductClassification"]=Value::Array(line.get_document_position_product_classification().into_iter().map(|x|json!({"ClassCode":x.class_code,"ClassName":x.class_name,"ListID":x.list_id,"ListVersionID":x.list_version_id})).collect());
        b["getDocumentPositionReferencedProduct"]=Value::Array(line.get_document_position_referenced_product().into_iter().map(|x|json!({"Name":x.name,"Description":x.description,"SellerAssignedID":x.seller_assigned_id,"BuyerAssignedID":x.buyer_assigned_id,"GlobalID":x.global_id,"UnitQuantity":x.unit_quantity,"UnitCode":x.unit_code,"IndustryAssignedID":x.industry_assigned_id,"GlobalIDType":x.global_idtype})).collect());
        {
            let x = line.get_document_position_product_origin_trade_country();
            b["getDocumentPositionProductOriginTradeCountry"] = json!({"Country":x.country});
        }
        {
            let x = line.get_document_position_seller_order_referenced_document();
            b["getDocumentPositionSellerOrderReferencedDocument"] =
                json!({"IssuerAssignedId":x.issuer_assigned_id,"LineId":x.line_id,"IssueDate":x.issue_date});
        }
        {
            let x = line.get_document_position_buyer_order_referenced_document();
            b["getDocumentPositionBuyerOrderReferencedDocument"] =
                json!({"IssuerAssignedId":x.issuer_assigned_id,"LineId":x.line_id,"IssueDate":x.issue_date});
        }
        {
            let x = line.get_document_position_quotation_referenced_document();
            b["getDocumentPositionQuotationReferencedDocument"] =
                json!({"IssuerAssignedId":x.issuer_assigned_id,"LineId":x.line_id,"IssueDate":x.issue_date});
        }
        {
            let x = line.get_document_position_contract_referenced_document();
            b["getDocumentPositionContractReferencedDocument"] =
                json!({"IssuerAssignedId":x.issuer_assigned_id,"LineId":x.line_id,"IssueDate":x.issue_date});
        }
        b["getDocumentPositionAdditionalReferencedDocument"]=Value::Array(line.get_document_position_additional_referenced_document().into_iter().map(|x|json!({"IssuerAssignedId":x.issuer_assigned_id,"TypeCode":x.type_code,"UriId":x.uri_id,"LineId":x.line_id,"Name":x.name,"RefTypeCode":x.ref_type_code,"IssueDate":x.issue_date,"BinaryDataFilename":x.binary_data_filename})).collect());
        b["getDocumentPositionUltimateCustomerOrderReferencedDocument"]=Value::Array(line.get_document_position_ultimate_customer_order_referenced_document().into_iter().map(|x|json!({"IssuerAssignedId":x.issuer_assigned_id,"LineId":x.line_id,"IssueDate":x.issue_date})).collect());
        {
            let x = line.get_document_position_gross_price();
            b["getDocumentPositionGrossPrice"] = json!({"Amount":x.amount,"BasisQuantity":x.basis_quantity,"BasisQuantityUnitCode":x.basis_quantity_unit_code});
        }
        b["getDocumentPositionGrossPriceAllowanceCharge"]=Value::Array(line.get_document_position_gross_price_allowance_charge().into_iter().map(|x|json!({"ActualAmount":x.actual_amount,"IsCharge":x.is_charge,"CalculationPercent":x.calculation_percent,"BasisAmount":x.basis_amount,"Reason":x.reason,"TaxTypeCode":x.tax_type_code,"TaxCategoryCode":x.tax_category_code,"RateApplicablePercent":x.rate_applicable_percent,"Sequence":x.sequence,"BasisQuantity":x.basis_quantity,"BasisQuantityUnitCode":x.basis_quantity_unit_code,"ReasonCode":x.reason_code})).collect());
        {
            let x = line.get_document_position_net_price();
            b["getDocumentPositionNetPrice"] = json!({"Amount":x.amount,"BasisQuantity":x.basis_quantity,"BasisQuantityUnitCode":x.basis_quantity_unit_code});
        }
        {
            let x = line.get_document_position_net_price_tax();
            b["getDocumentPositionNetPriceTax"] = json!({"CategoryCode":x.category_code,"TypeCode":x.type_code,"RateApplicablePercent":x.rate_applicable_percent,"CalculatedAmount":x.calculated_amount,"ExemptionReason":x.exemption_reason,"ExemptionReasonCode":x.exemption_reason_code});
        }
        {
            let x = line.get_document_position_quantity();
            b["getDocumentPositionQuantity"] = json!({"BilledQuantity":x.billed_quantity,"BilledQuantityUnitCode":x.billed_quantity_unit_code,"ChargeFreeQuantity":x.charge_free_quantity,"ChargeFreeQuantityUnitCpde":x.charge_free_quantity_unit_cpde,"PackageQuantity":x.package_quantity,"PackageQuantityUnitCode":x.package_quantity_unit_code});
        }
        {
            let x = line.get_document_position_supply_chain_event();
            b["getDocumentPositionSupplyChainEvent"] = json!({"Date":x.date});
        }
        {
            let x = line.get_document_position_despatch_advice_referenced_document();
            b["getDocumentPositionDespatchAdviceReferencedDocument"] =
                json!({"IssuerAssignedId":x.issuer_assigned_id,"LineId":x.line_id,"IssueDate":x.issue_date});
        }
        {
            let x = line.get_document_position_receiving_advice_referenced_document();
            b["getDocumentPositionReceivingAdviceReferencedDocument"] =
                json!({"IssuerAssignedId":x.issuer_assigned_id,"LineId":x.line_id,"IssueDate":x.issue_date});
        }
        {
            let x = line.get_document_position_delivery_note_referenced_document();
            b["getDocumentPositionDeliveryNoteReferencedDocument"] =
                json!({"IssuerAssignedId":x.issuer_assigned_id,"LineId":x.line_id,"IssueDate":x.issue_date});
        }
        b["getDocumentPositionTax"]=Value::Array(line.get_document_position_tax().into_iter().map(|x|json!({"CategoryCode":x.category_code,"TypeCode":x.type_code,"RateApplicablePercent":x.rate_applicable_percent,"CalculatedAmount":x.calculated_amount,"ExemptionReason":x.exemption_reason,"ExemptionReasonCode":x.exemption_reason_code})).collect());
        {
            let x = line.get_document_position_billing_period();
            b["getDocumentPositionBillingPeriod"] = json!({"StartDate":x.start_date,"EndDate":x.end_date});
        }
        b["getDocumentPositionAllowanceCharge"]=Value::Array(line.get_document_position_allowance_charge().into_iter().map(|x|json!({"ActualAmount":x.actual_amount,"IsCharge":x.is_charge,"CalculationPercent":x.calculation_percent,"BasisAmount":x.basis_amount,"Reason":x.reason,"TaxTypeCode":x.tax_type_code,"TaxCategoryCode":x.tax_category_code,"RateApplicablePercent":x.rate_applicable_percent,"Sequence":x.sequence,"BasisQuantity":x.basis_quantity,"BasisQuantityUnitCode":x.basis_quantity_unit_code,"ReasonCode":x.reason_code})).collect());
        b["getDocumentPositionAllowanceCharge2"]=Value::Array(line.get_document_position_allowance_charge2().into_iter().map(|x|json!({"ActualAmount":x.actual_amount,"IsCharge":x.is_charge,"CalculationPercent":x.calculation_percent,"BasisAmount":x.basis_amount,"ReasonCode":x.reason_code,"Reason":x.reason})).collect());
        {
            let x = line.get_document_position_line_summation();
            b["getDocumentPositionLineSummation"] = json!({"LineTotalAmount":x.line_total_amount,"TotalAllowanceChargeAmount":x.total_allowance_charge_amount});
        }
        {
            let x = line.get_document_position_line_summation_simple();
            b["getDocumentPositionLineSummationSimple"] = json!({"LineTotalAmount":x.line_total_amount});
        }
        {
            let x = line.get_document_position_line_summation_ext();
            b["getDocumentPositionLineSummationExt"] = json!({"LineTotalAmount":x.line_total_amount,"ChargeTotalAmount":x.charge_total_amount,"AllowanceTotalAmount":x.allowance_total_amount,"TaxTotalAmount":x.tax_total_amount,"GrandTotalAmount":x.grand_total_amount,"TotalAllowanceChargeAmount":x.total_allowance_charge_amount});
        }
        {
            let x = line.get_document_position_invoice_referenced_document();
            b["getDocumentPositionInvoiceReferencedDocument"] = json!({"IssuerAssignedId":x.issuer_assigned_id,"Lineid":x.lineid,"TypeCode":x.type_code,"IssueDate":x.issue_date});
        }
        b["getDocumentPositionAdditionalReferencedObjDocument"]=Value::Array(line.get_document_position_additional_referenced_obj_document().into_iter().map(|x|json!({"IssuerAssignedId":x.issuer_assigned_id,"TypeCode":x.type_code,"RefTypeCode":x.ref_type_code})).collect());
        {
            let x = line.get_document_position_receivable_specified_trade_accounting_account();
            b["getDocumentPositionReceivableSpecifiedTradeAccountingAccount"] =
                json!({"Id":x.id,"TypeCode":x.type_code});
        }
        lines.push(b);
    }
    a["lines"] = Value::Array(lines);

    a
}
fn normalize(v: &Value) -> Value {
    match v {
        Value::Object(o) if o.contains_key("date") && o.contains_key("timezone_type") => json!(
            o["date"]
                .as_str()
                .unwrap_or_default()
                .chars()
                .take(10)
                .filter(|c| *c != '-')
                .collect::<String>()
        ),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.to_lowercase(), normalize(v))).collect()),
        Value::Array(a) if a.is_empty() => json!(""),
        Value::Array(a) => Value::Array(a.iter().map(normalize).collect()),
        Value::String(s) if s.len() == 10 && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-' => {
            json!(s.replace('-', ""))
        }
        Value::Null => json!(""),
        _ => v.clone(),
    }
}
fn equivalent(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|other| equivalent(v, other)))
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(u, v)| equivalent(u, v))
        }
        (Value::Number(x), Value::String(y)) => {
            x.as_f64() == if y.is_empty() { Some(0.) } else { y.parse().ok() }
        }
        (Value::Bool(x), Value::String(y)) => *y == x.to_string() || (!x && y.is_empty()),
        _ => a == b,
    }
}
#[test]
fn php_profiles() -> Result<(), Box<dyn std::error::Error>> {
    let fixture: Value = serde_json::from_str(include_str!("../../../conformance/fixtures/profiles.json"))?;
    let cases = fixture["cases"].as_array().ok_or("missing cases")?;
    assert_eq!(cases.len(), 33);
    for case in cases {
        let out = &case["out"];
        let doc = Document::read(out["xml"].as_str().ok_or("missing XML")?)?;
        assert_eq!(out["read"]["profile"], doc.profile() as u8);
        assert_eq!(
            doc.validate().len(),
            out["read"]["errors"].as_array().ok_or("missing errors")?.len()
        );
        let actual = snapshot(&doc);
        for (name, expected) in out["read"]["getters"].as_object().ok_or("missing getters")? {
            let mut want = normalize(expected);
            let mut got = normalize(&actual[name]);
            if name.ends_with("GlobalId") || name.ends_with("TaxRegistration") {
                want = want
                    .as_object()
                    .and_then(|o| o.values().next())
                    .ok_or("missing ID list")?
                    .clone();
                if let Some(rows) = got.as_array() {
                    let mut ids = json!({});
                    for row in rows {
                        ids[row["schemeid"].as_str().ok_or("missing scheme")?.to_lowercase()] =
                            row["identifier"].clone()
                    }
                    got = ids;
                }
            } else if name.ends_with("ReferencedDocuments")
                || matches!(
                    name.as_str(),
                    "getDocumentNotes" | "getDocumentAllowanceCharges" | "getDocumentPaymentTerms"
                )
            {
                want = want
                    .as_object()
                    .and_then(|o| o.values().next())
                    .ok_or("missing list")?
                    .clone();
            }
            assert!(equivalent(&want, &got), "{}: {name}", case["id"]);
        }
    }
    Ok(())
}
