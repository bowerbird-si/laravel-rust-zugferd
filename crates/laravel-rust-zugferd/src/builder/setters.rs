// Generated from PHP builder signatures.
use super::Builder;

/// Arguments of setDocumentInformation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentInformationInput<'a> {
    /// The documentNo argument.
    pub document_no: &'a str,
    /// The documentTypeCode argument.
    pub document_type_code: &'a str,
    /// The documentDate argument.
    pub document_date: &'a str,
    /// The invoiceCurrency argument.
    pub invoice_currency: &'a str,
    /// The documentName argument.
    pub document_name: &'a str,
    /// The documentLanguage argument.
    pub document_language: &'a str,
    /// The effectiveSpecifiedPeriod argument.
    pub effective_specified_period: &'a str,
}
impl Builder {
    /// Apply setDocumentInformation to this invoice.
    pub fn set_document_information(&mut self, input: SetDocumentInformationInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentInformation",
            &[
                input.document_no,
                input.document_type_code,
                input.document_date,
                input.invoice_currency,
                input.document_name,
                input.document_language,
                input.effective_specified_period,
            ],
        )
    }
}

/// Arguments of setDocumentGeneralPaymentInformation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentGeneralPaymentInformationInput<'a> {
    /// The creditorReferenceID argument.
    pub creditor_reference_id: &'a str,
    /// The paymentReference argument.
    pub payment_reference: &'a str,
}
impl Builder {
    /// Apply setDocumentGeneralPaymentInformation to this invoice.
    pub fn set_document_general_payment_information(
        &mut self,
        input: SetDocumentGeneralPaymentInformationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentGeneralPaymentInformation",
            &[input.creditor_reference_id, input.payment_reference],
        )
    }
}
impl Builder {
    /// Apply setDocumentBuyerReference to this invoice.
    pub fn set_document_buyer_reference(&mut self, value: &str) -> &mut Self {
        self.apply("setDocumentBuyerReference", &[value])
    }
}
impl Builder {
    /// Apply setDocumentRoutingId to this invoice.
    pub fn set_document_routing_id(&mut self, value: &str) -> &mut Self {
        self.apply("setDocumentRoutingId", &[value])
    }
}
impl Builder {
    /// Apply setDocumentBusinessProcess to this invoice.
    pub fn set_document_business_process(&mut self, value: &str) -> &mut Self {
        self.apply("setDocumentBusinessProcess", &[value])
    }
}
impl Builder {
    /// Apply setIsDocumentCopy to this invoice.
    pub fn set_is_document_copy(&mut self) -> &mut Self {
        self.apply("setIsDocumentCopy", &[])
    }
}
impl Builder {
    /// Apply setIsTestDocument to this invoice.
    pub fn set_is_test_document(&mut self) -> &mut Self {
        self.apply("setIsTestDocument", &[])
    }
}

/// Arguments of setForeignCurrency. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetForeignCurrencyInput<'a> {
    /// The foreignCurrencyCode argument.
    pub foreign_currency_code: &'a str,
    /// The foreignTaxAmount argument.
    pub foreign_tax_amount: &'a str,
    /// The exchangeRate argument.
    pub exchange_rate: &'a str,
}
impl Builder {
    /// Apply setForeignCurrency to this invoice.
    pub fn set_foreign_currency(&mut self, input: SetForeignCurrencyInput<'_>) -> &mut Self {
        self.apply(
            "setForeignCurrency",
            &[
                input.foreign_currency_code,
                input.foreign_tax_amount,
                input.exchange_rate,
            ],
        )
    }
}

/// Arguments of addDocumentNote. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentNoteInput<'a> {
    /// The content argument.
    pub content: &'a str,
    /// The contentCode argument.
    pub content_code: &'a str,
    /// The subjectCode argument.
    pub subject_code: &'a str,
}
impl Builder {
    /// Apply addDocumentNote to this invoice.
    pub fn add_document_note(&mut self, input: AddDocumentNoteInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentNote",
            &[input.content, input.content_code, input.subject_code],
        )
    }
}

/// Arguments of setDocumentSeller. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentSellerInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentSeller to this invoice.
    pub fn set_document_seller(&mut self, input: SetDocumentSellerInput<'_>) -> &mut Self {
        self.apply("setDocumentSeller", &[input.name, input.id, input.description])
    }
}
impl Builder {
    /// Apply addDocumentSellerId to this invoice.
    pub fn add_document_seller_id(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentSellerId", &[value])
    }
}

/// Arguments of addDocumentSellerGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentSellerGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentSellerGlobalId to this invoice.
    pub fn add_document_seller_global_id(&mut self, input: AddDocumentSellerGlobalIdInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentSellerGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentSellerTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentSellerTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentSellerTaxRegistration to this invoice.
    pub fn add_document_seller_tax_registration(
        &mut self,
        input: AddDocumentSellerTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentSellerTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}
impl Builder {
    /// Apply addDocumentSellerVATRegistrationNumber to this invoice.
    pub fn add_document_seller_vatregistration_number(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentSellerVATRegistrationNumber", &[value])
    }
}
impl Builder {
    /// Apply addDocumentSellerTaxNumber to this invoice.
    pub fn add_document_seller_tax_number(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentSellerTaxNumber", &[value])
    }
}

/// Arguments of setDocumentSellerAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentSellerAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentSellerAddress to this invoice.
    pub fn set_document_seller_address(&mut self, input: SetDocumentSellerAddressInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentSellerAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentSellerLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentSellerLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentSellerLegalOrganisation to this invoice.
    pub fn set_document_seller_legal_organisation(
        &mut self,
        input: SetDocumentSellerLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentSellerLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentSellerContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentSellerContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentSellerContact to this invoice.
    pub fn set_document_seller_contact(&mut self, input: SetDocumentSellerContactInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentSellerContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentSellerContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentSellerContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentSellerContact to this invoice.
    pub fn add_document_seller_contact(&mut self, input: AddDocumentSellerContactInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentSellerContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of setDocumentSellerCommunication. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentSellerCommunicationInput<'a> {
    /// The uriScheme argument.
    pub uri_scheme: &'a str,
    /// The uri argument.
    pub uri: &'a str,
}
impl Builder {
    /// Apply setDocumentSellerCommunication to this invoice.
    pub fn set_document_seller_communication(
        &mut self,
        input: SetDocumentSellerCommunicationInput<'_>,
    ) -> &mut Self {
        self.apply("setDocumentSellerCommunication", &[input.uri_scheme, input.uri])
    }
}

/// Arguments of setDocumentBuyer. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentBuyerInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentBuyer to this invoice.
    pub fn set_document_buyer(&mut self, input: SetDocumentBuyerInput<'_>) -> &mut Self {
        self.apply("setDocumentBuyer", &[input.name, input.id, input.description])
    }
}
impl Builder {
    /// Apply addDocumentBuyerId to this invoice.
    pub fn add_document_buyer_id(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentBuyerId", &[value])
    }
}

/// Arguments of addDocumentBuyerGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentBuyerGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentBuyerGlobalId to this invoice.
    pub fn add_document_buyer_global_id(&mut self, input: AddDocumentBuyerGlobalIdInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentBuyerGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentBuyerTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentBuyerTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentBuyerTaxRegistration to this invoice.
    pub fn add_document_buyer_tax_registration(
        &mut self,
        input: AddDocumentBuyerTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentBuyerTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}
impl Builder {
    /// Apply addDocumentBuyerVATRegistrationNumber to this invoice.
    pub fn add_document_buyer_vatregistration_number(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentBuyerVATRegistrationNumber", &[value])
    }
}
impl Builder {
    /// Apply addDocumentBuyerTaxNumber to this invoice.
    pub fn add_document_buyer_tax_number(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentBuyerTaxNumber", &[value])
    }
}

/// Arguments of setDocumentBuyerAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentBuyerAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentBuyerAddress to this invoice.
    pub fn set_document_buyer_address(&mut self, input: SetDocumentBuyerAddressInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentBuyerAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentBuyerLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentBuyerLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentBuyerLegalOrganisation to this invoice.
    pub fn set_document_buyer_legal_organisation(
        &mut self,
        input: SetDocumentBuyerLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentBuyerLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentBuyerContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentBuyerContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentBuyerContact to this invoice.
    pub fn set_document_buyer_contact(&mut self, input: SetDocumentBuyerContactInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentBuyerContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentBuyerContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentBuyerContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentBuyerContact to this invoice.
    pub fn add_document_buyer_contact(&mut self, input: AddDocumentBuyerContactInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentBuyerContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of setDocumentBuyerCommunication. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentBuyerCommunicationInput<'a> {
    /// The uriScheme argument.
    pub uri_scheme: &'a str,
    /// The uri argument.
    pub uri: &'a str,
}
impl Builder {
    /// Apply setDocumentBuyerCommunication to this invoice.
    pub fn set_document_buyer_communication(
        &mut self,
        input: SetDocumentBuyerCommunicationInput<'_>,
    ) -> &mut Self {
        self.apply("setDocumentBuyerCommunication", &[input.uri_scheme, input.uri])
    }
}

/// Arguments of setDocumentSellerTaxRepresentativeTradeParty. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentSellerTaxRepresentativeTradePartyInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentSellerTaxRepresentativeTradeParty to this invoice.
    pub fn set_document_seller_tax_representative_trade_party(
        &mut self,
        input: SetDocumentSellerTaxRepresentativeTradePartyInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentSellerTaxRepresentativeTradeParty",
            &[input.name, input.id, input.description],
        )
    }
}

/// Arguments of addDocumentSellerTaxRepresentativeGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentSellerTaxRepresentativeGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentSellerTaxRepresentativeGlobalId to this invoice.
    pub fn add_document_seller_tax_representative_global_id(
        &mut self,
        input: AddDocumentSellerTaxRepresentativeGlobalIdInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentSellerTaxRepresentativeGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentSellerTaxRepresentativeTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentSellerTaxRepresentativeTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentSellerTaxRepresentativeTaxRegistration to this invoice.
    pub fn add_document_seller_tax_representative_tax_registration(
        &mut self,
        input: AddDocumentSellerTaxRepresentativeTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentSellerTaxRepresentativeTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}

/// Arguments of setDocumentSellerTaxRepresentativeAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentSellerTaxRepresentativeAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentSellerTaxRepresentativeAddress to this invoice.
    pub fn set_document_seller_tax_representative_address(
        &mut self,
        input: SetDocumentSellerTaxRepresentativeAddressInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentSellerTaxRepresentativeAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentSellerTaxRepresentativeLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentSellerTaxRepresentativeLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentSellerTaxRepresentativeLegalOrganisation to this invoice.
    pub fn set_document_seller_tax_representative_legal_organisation(
        &mut self,
        input: SetDocumentSellerTaxRepresentativeLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentSellerTaxRepresentativeLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentSellerTaxRepresentativeContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentSellerTaxRepresentativeContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentSellerTaxRepresentativeContact to this invoice.
    pub fn set_document_seller_tax_representative_contact(
        &mut self,
        input: SetDocumentSellerTaxRepresentativeContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentSellerTaxRepresentativeContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentSellerTaxRepresentativeContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentSellerTaxRepresentativeContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentSellerTaxRepresentativeContact to this invoice.
    pub fn add_document_seller_tax_representative_contact(
        &mut self,
        input: AddDocumentSellerTaxRepresentativeContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentSellerTaxRepresentativeContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of setDocumentBuyerTaxRepresentativeTradeParty. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentBuyerTaxRepresentativeTradePartyInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentBuyerTaxRepresentativeTradeParty to this invoice.
    pub fn set_document_buyer_tax_representative_trade_party(
        &mut self,
        input: SetDocumentBuyerTaxRepresentativeTradePartyInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentBuyerTaxRepresentativeTradeParty",
            &[input.name, input.id, input.description],
        )
    }
}

/// Arguments of addDocumentBuyerTaxRepresentativeGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentBuyerTaxRepresentativeGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentBuyerTaxRepresentativeGlobalId to this invoice.
    pub fn add_document_buyer_tax_representative_global_id(
        &mut self,
        input: AddDocumentBuyerTaxRepresentativeGlobalIdInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentBuyerTaxRepresentativeGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentBuyerTaxRepresentativeTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentBuyerTaxRepresentativeTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentBuyerTaxRepresentativeTaxRegistration to this invoice.
    pub fn add_document_buyer_tax_representative_tax_registration(
        &mut self,
        input: AddDocumentBuyerTaxRepresentativeTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentBuyerTaxRepresentativeTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}

/// Arguments of setDocumentBuyerTaxRepresentativeAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentBuyerTaxRepresentativeAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentBuyerTaxRepresentativeAddress to this invoice.
    pub fn set_document_buyer_tax_representative_address(
        &mut self,
        input: SetDocumentBuyerTaxRepresentativeAddressInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentBuyerTaxRepresentativeAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentBuyerTaxRepresentativeLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentBuyerTaxRepresentativeLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentBuyerTaxRepresentativeLegalOrganisation to this invoice.
    pub fn set_document_buyer_tax_representative_legal_organisation(
        &mut self,
        input: SetDocumentBuyerTaxRepresentativeLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentBuyerTaxRepresentativeLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentBuyerTaxRepresentativeContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentBuyerTaxRepresentativeContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentBuyerTaxRepresentativeContact to this invoice.
    pub fn set_document_buyer_tax_representative_contact(
        &mut self,
        input: SetDocumentBuyerTaxRepresentativeContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentBuyerTaxRepresentativeContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentBuyerTaxRepresentativeContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentBuyerTaxRepresentativeContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentBuyerTaxRepresentativeContact to this invoice.
    pub fn add_document_buyer_tax_representative_contact(
        &mut self,
        input: AddDocumentBuyerTaxRepresentativeContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentBuyerTaxRepresentativeContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of setDocumentProductEndUser. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentProductEndUserInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentProductEndUser to this invoice.
    pub fn set_document_product_end_user(&mut self, input: SetDocumentProductEndUserInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentProductEndUser",
            &[input.name, input.id, input.description],
        )
    }
}

/// Arguments of addDocumentProductEndUserGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentProductEndUserGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentProductEndUserGlobalId to this invoice.
    pub fn add_document_product_end_user_global_id(
        &mut self,
        input: AddDocumentProductEndUserGlobalIdInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentProductEndUserGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentProductEndUserTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentProductEndUserTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentProductEndUserTaxRegistration to this invoice.
    pub fn add_document_product_end_user_tax_registration(
        &mut self,
        input: AddDocumentProductEndUserTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentProductEndUserTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}

/// Arguments of setDocumentProductEndUserAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentProductEndUserAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentProductEndUserAddress to this invoice.
    pub fn set_document_product_end_user_address(
        &mut self,
        input: SetDocumentProductEndUserAddressInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentProductEndUserAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentProductEndUserLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentProductEndUserLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentProductEndUserLegalOrganisation to this invoice.
    pub fn set_document_product_end_user_legal_organisation(
        &mut self,
        input: SetDocumentProductEndUserLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentProductEndUserLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentProductEndUserContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentProductEndUserContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentProductEndUserContact to this invoice.
    pub fn set_document_product_end_user_contact(
        &mut self,
        input: SetDocumentProductEndUserContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentProductEndUserContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentProductEndUserContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentProductEndUserContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentProductEndUserContact to this invoice.
    pub fn add_document_product_end_user_contact(
        &mut self,
        input: AddDocumentProductEndUserContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentProductEndUserContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of setDocumentShipTo. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentShipToInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentShipTo to this invoice.
    pub fn set_document_ship_to(&mut self, input: SetDocumentShipToInput<'_>) -> &mut Self {
        self.apply("setDocumentShipTo", &[input.name, input.id, input.description])
    }
}
impl Builder {
    /// Apply addDocumentShipTolId to this invoice.
    pub fn add_document_ship_tol_id(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentShipTolId", &[value])
    }
}

/// Arguments of addDocumentShipToGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentShipToGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentShipToGlobalId to this invoice.
    pub fn add_document_ship_to_global_id(&mut self, input: AddDocumentShipToGlobalIdInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentShipToGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentShipToTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentShipToTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentShipToTaxRegistration to this invoice.
    pub fn add_document_ship_to_tax_registration(
        &mut self,
        input: AddDocumentShipToTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentShipToTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}

/// Arguments of setDocumentShipToAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentShipToAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentShipToAddress to this invoice.
    pub fn set_document_ship_to_address(&mut self, input: SetDocumentShipToAddressInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentShipToAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentShipToLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentShipToLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentShipToLegalOrganisation to this invoice.
    pub fn set_document_ship_to_legal_organisation(
        &mut self,
        input: SetDocumentShipToLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentShipToLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentShipToContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentShipToContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentShipToContact to this invoice.
    pub fn set_document_ship_to_contact(&mut self, input: SetDocumentShipToContactInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentShipToContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentShipToContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentShipToContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentShipToContact to this invoice.
    pub fn add_document_ship_to_contact(&mut self, input: AddDocumentShipToContactInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentShipToContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of setDocumentUltimateShipTo. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentUltimateShipToInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentUltimateShipTo to this invoice.
    pub fn set_document_ultimate_ship_to(&mut self, input: SetDocumentUltimateShipToInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentUltimateShipTo",
            &[input.name, input.id, input.description],
        )
    }
}
impl Builder {
    /// Apply addDocumentUltimateShipToId to this invoice.
    pub fn add_document_ultimate_ship_to_id(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentUltimateShipToId", &[value])
    }
}

/// Arguments of addDocumentUltimateShipToGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentUltimateShipToGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentUltimateShipToGlobalId to this invoice.
    pub fn add_document_ultimate_ship_to_global_id(
        &mut self,
        input: AddDocumentUltimateShipToGlobalIdInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentUltimateShipToGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentUltimateShipToTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentUltimateShipToTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentUltimateShipToTaxRegistration to this invoice.
    pub fn add_document_ultimate_ship_to_tax_registration(
        &mut self,
        input: AddDocumentUltimateShipToTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentUltimateShipToTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}

/// Arguments of setDocumentUltimateShipToAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentUltimateShipToAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentUltimateShipToAddress to this invoice.
    pub fn set_document_ultimate_ship_to_address(
        &mut self,
        input: SetDocumentUltimateShipToAddressInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentUltimateShipToAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentUltimateShipToLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentUltimateShipToLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentUltimateShipToLegalOrganisation to this invoice.
    pub fn set_document_ultimate_ship_to_legal_organisation(
        &mut self,
        input: SetDocumentUltimateShipToLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentUltimateShipToLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentUltimateShipToContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentUltimateShipToContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentUltimateShipToContact to this invoice.
    pub fn set_document_ultimate_ship_to_contact(
        &mut self,
        input: SetDocumentUltimateShipToContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentUltimateShipToContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentUltimateShipToContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentUltimateShipToContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentUltimateShipToContact to this invoice.
    pub fn add_document_ultimate_ship_to_contact(
        &mut self,
        input: AddDocumentUltimateShipToContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentUltimateShipToContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of setDocumentShipFrom. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentShipFromInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentShipFrom to this invoice.
    pub fn set_document_ship_from(&mut self, input: SetDocumentShipFromInput<'_>) -> &mut Self {
        self.apply("setDocumentShipFrom", &[input.name, input.id, input.description])
    }
}
impl Builder {
    /// Apply addDocumentShipFromId to this invoice.
    pub fn add_document_ship_from_id(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentShipFromId", &[value])
    }
}

/// Arguments of addDocumentShipFromGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentShipFromGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentShipFromGlobalId to this invoice.
    pub fn add_document_ship_from_global_id(
        &mut self,
        input: AddDocumentShipFromGlobalIdInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentShipFromGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentShipFromTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentShipFromTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentShipFromTaxRegistration to this invoice.
    pub fn add_document_ship_from_tax_registration(
        &mut self,
        input: AddDocumentShipFromTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentShipFromTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}

/// Arguments of setDocumentShipFromAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentShipFromAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentShipFromAddress to this invoice.
    pub fn set_document_ship_from_address(
        &mut self,
        input: SetDocumentShipFromAddressInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentShipFromAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentShipFromLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentShipFromLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentShipFromLegalOrganisation to this invoice.
    pub fn set_document_ship_from_legal_organisation(
        &mut self,
        input: SetDocumentShipFromLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentShipFromLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentShipFromContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentShipFromContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentShipFromContact to this invoice.
    pub fn set_document_ship_from_contact(
        &mut self,
        input: SetDocumentShipFromContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentShipFromContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentShipFromContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentShipFromContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentShipFromContact to this invoice.
    pub fn add_document_ship_from_contact(
        &mut self,
        input: AddDocumentShipFromContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentShipFromContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of setDocumentInvoicer. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentInvoicerInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentInvoicer to this invoice.
    pub fn set_document_invoicer(&mut self, input: SetDocumentInvoicerInput<'_>) -> &mut Self {
        self.apply("setDocumentInvoicer", &[input.name, input.id, input.description])
    }
}
impl Builder {
    /// Apply addDocumentInvoicerId to this invoice.
    pub fn add_document_invoicer_id(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentInvoicerId", &[value])
    }
}

/// Arguments of addDocumentInvoicerGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentInvoicerGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentInvoicerGlobalId to this invoice.
    pub fn add_document_invoicer_global_id(
        &mut self,
        input: AddDocumentInvoicerGlobalIdInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentInvoicerGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentInvoicerTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentInvoicerTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentInvoicerTaxRegistration to this invoice.
    pub fn add_document_invoicer_tax_registration(
        &mut self,
        input: AddDocumentInvoicerTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentInvoicerTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}

/// Arguments of setDocumentInvoicerAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentInvoicerAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentInvoicerAddress to this invoice.
    pub fn set_document_invoicer_address(&mut self, input: SetDocumentInvoicerAddressInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentInvoicerAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentInvoicerLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentInvoicerLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentInvoicerLegalOrganisation to this invoice.
    pub fn set_document_invoicer_legal_organisation(
        &mut self,
        input: SetDocumentInvoicerLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentInvoicerLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentInvoicerContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentInvoicerContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentInvoicerContact to this invoice.
    pub fn set_document_invoicer_contact(&mut self, input: SetDocumentInvoicerContactInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentInvoicerContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentInvoicerContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentInvoicerContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentInvoicerContact to this invoice.
    pub fn add_document_invoicer_contact(&mut self, input: AddDocumentInvoicerContactInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentInvoicerContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of setDocumentInvoicee. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentInvoiceeInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentInvoicee to this invoice.
    pub fn set_document_invoicee(&mut self, input: SetDocumentInvoiceeInput<'_>) -> &mut Self {
        self.apply("setDocumentInvoicee", &[input.name, input.id, input.description])
    }
}
impl Builder {
    /// Apply addDocumentInvoiceeId to this invoice.
    pub fn add_document_invoicee_id(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentInvoiceeId", &[value])
    }
}

/// Arguments of addDocumentInvoiceeGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentInvoiceeGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentInvoiceeGlobalId to this invoice.
    pub fn add_document_invoicee_global_id(
        &mut self,
        input: AddDocumentInvoiceeGlobalIdInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentInvoiceeGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentInvoiceeTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentInvoiceeTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentInvoiceeTaxRegistration to this invoice.
    pub fn add_document_invoicee_tax_registration(
        &mut self,
        input: AddDocumentInvoiceeTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentInvoiceeTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}

/// Arguments of setDocumentInvoiceeAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentInvoiceeAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentInvoiceeAddress to this invoice.
    pub fn set_document_invoicee_address(&mut self, input: SetDocumentInvoiceeAddressInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentInvoiceeAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentInvoiceeLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentInvoiceeLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentInvoiceeLegalOrganisation to this invoice.
    pub fn set_document_invoicee_legal_organisation(
        &mut self,
        input: SetDocumentInvoiceeLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentInvoiceeLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentInvoiceeContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentInvoiceeContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentInvoiceeContact to this invoice.
    pub fn set_document_invoicee_contact(&mut self, input: SetDocumentInvoiceeContactInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentInvoiceeContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentInvoiceeContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentInvoiceeContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentInvoiceeContact to this invoice.
    pub fn add_document_invoicee_contact(&mut self, input: AddDocumentInvoiceeContactInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentInvoiceeContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of setDocumentPayee. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPayeeInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentPayee to this invoice.
    pub fn set_document_payee(&mut self, input: SetDocumentPayeeInput<'_>) -> &mut Self {
        self.apply("setDocumentPayee", &[input.name, input.id, input.description])
    }
}
impl Builder {
    /// Apply addDocumentPayeeId to this invoice.
    pub fn add_document_payee_id(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentPayeeId", &[value])
    }
}

/// Arguments of addDocumentPayeeGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPayeeGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentPayeeGlobalId to this invoice.
    pub fn add_document_payee_global_id(&mut self, input: AddDocumentPayeeGlobalIdInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentPayeeGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentPayeeTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPayeeTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentPayeeTaxRegistration to this invoice.
    pub fn add_document_payee_tax_registration(
        &mut self,
        input: AddDocumentPayeeTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPayeeTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}

/// Arguments of setDocumentPayeeAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPayeeAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentPayeeAddress to this invoice.
    pub fn set_document_payee_address(&mut self, input: SetDocumentPayeeAddressInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentPayeeAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentPayeeLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPayeeLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentPayeeLegalOrganisation to this invoice.
    pub fn set_document_payee_legal_organisation(
        &mut self,
        input: SetDocumentPayeeLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPayeeLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentPayeeContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPayeeContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentPayeeContact to this invoice.
    pub fn set_document_payee_contact(&mut self, input: SetDocumentPayeeContactInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentPayeeContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentPayeeContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPayeeContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentPayeeContact to this invoice.
    pub fn add_document_payee_contact(&mut self, input: AddDocumentPayeeContactInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentPayeeContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}
impl Builder {
    /// Apply setDocumentDeliveryTerms to this invoice.
    pub fn set_document_delivery_terms(&mut self, value: &str) -> &mut Self {
        self.apply("setDocumentDeliveryTerms", &[value])
    }
}

/// Arguments of setDocumentSellerOrderReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentSellerOrderReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentSellerOrderReferencedDocument to this invoice.
    pub fn set_document_seller_order_referenced_document(
        &mut self,
        input: SetDocumentSellerOrderReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentSellerOrderReferencedDocument",
            &[input.issuer_assigned_id, input.issue_date],
        )
    }
}

/// Arguments of setDocumentBuyerOrderReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentBuyerOrderReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentBuyerOrderReferencedDocument to this invoice.
    pub fn set_document_buyer_order_referenced_document(
        &mut self,
        input: SetDocumentBuyerOrderReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentBuyerOrderReferencedDocument",
            &[input.issuer_assigned_id, input.issue_date],
        )
    }
}

/// Arguments of setDocumentQuotationReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentQuotationReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentQuotationReferencedDocument to this invoice.
    pub fn set_document_quotation_referenced_document(
        &mut self,
        input: SetDocumentQuotationReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentQuotationReferencedDocument",
            &[input.issuer_assigned_id, input.issue_date],
        )
    }
}

/// Arguments of setDocumentContractReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentContractReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentContractReferencedDocument to this invoice.
    pub fn set_document_contract_referenced_document(
        &mut self,
        input: SetDocumentContractReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentContractReferencedDocument",
            &[input.issuer_assigned_id, input.issue_date],
        )
    }
}

/// Arguments of addDocumentAdditionalReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentAdditionalReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The uriId argument.
    pub uri_id: &'a str,
    /// The name argument.
    pub name: &'a str,
    /// The refTypeCode argument.
    pub ref_type_code: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
    /// The binaryDataFilename argument.
    pub binary_data_filename: &'a str,
    /// The base64EncodedData argument.
    pub base64_encoded_data: &'a str,
}
impl Builder {
    /// Apply addDocumentAdditionalReferencedDocument to this invoice.
    pub fn add_document_additional_referenced_document(
        &mut self,
        input: AddDocumentAdditionalReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentAdditionalReferencedDocument",
            &[
                input.issuer_assigned_id,
                input.type_code,
                input.uri_id,
                input.name,
                input.ref_type_code,
                input.issue_date,
                input.binary_data_filename,
                input.base64_encoded_data,
            ],
        )
    }
}

/// Arguments of addDocumentInvoiceSupportingDocumentWithUri. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentInvoiceSupportingDocumentWithUriInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The uriId argument.
    pub uri_id: &'a str,
    /// The name argument.
    pub name: &'a str,
}
impl Builder {
    /// Apply addDocumentInvoiceSupportingDocumentWithUri to this invoice.
    pub fn add_document_invoice_supporting_document_with_uri(
        &mut self,
        input: AddDocumentInvoiceSupportingDocumentWithUriInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentInvoiceSupportingDocumentWithUri",
            &[input.issuer_assigned_id, input.uri_id, input.name],
        )
    }
}
impl Builder {
    /// Apply addDocumentTenderOrLotReferenceDocument to this invoice.
    pub fn add_document_tender_or_lot_reference_document(&mut self, value: &str) -> &mut Self {
        self.apply("addDocumentTenderOrLotReferenceDocument", &[value])
    }
}

/// Arguments of addDocumentInvoicedObjectReferenceDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentInvoicedObjectReferenceDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The refTypeCode argument.
    pub ref_type_code: &'a str,
}
impl Builder {
    /// Apply addDocumentInvoicedObjectReferenceDocument to this invoice.
    pub fn add_document_invoiced_object_reference_document(
        &mut self,
        input: AddDocumentInvoicedObjectReferenceDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentInvoicedObjectReferenceDocument",
            &[input.issuer_assigned_id, input.ref_type_code],
        )
    }
}

/// Arguments of addDocumentInvoiceSupportingDocumentWithBase64Data. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentInvoiceSupportingDocumentWithBase64DataInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The attachmentFilename argument.
    pub attachment_filename: &'a str,
    /// The base64EncodedData argument.
    pub base64_encoded_data: &'a str,
    /// The name argument.
    pub name: &'a str,
}
impl Builder {
    /// Apply addDocumentInvoiceSupportingDocumentWithBase64Data to this invoice.
    pub fn add_document_invoice_supporting_document_with_base64_data(
        &mut self,
        input: AddDocumentInvoiceSupportingDocumentWithBase64DataInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentInvoiceSupportingDocumentWithBase64Data",
            &[
                input.issuer_assigned_id,
                input.attachment_filename,
                input.base64_encoded_data,
                input.name,
            ],
        )
    }
}

/// Arguments of setDocumentInvoiceReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentInvoiceReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentInvoiceReferencedDocument to this invoice.
    pub fn set_document_invoice_referenced_document(
        &mut self,
        input: SetDocumentInvoiceReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentInvoiceReferencedDocument",
            &[input.issuer_assigned_id, input.type_code, input.issue_date],
        )
    }
}

/// Arguments of addDocumentInvoiceReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentInvoiceReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply addDocumentInvoiceReferencedDocument to this invoice.
    pub fn add_document_invoice_referenced_document(
        &mut self,
        input: AddDocumentInvoiceReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentInvoiceReferencedDocument",
            &[input.issuer_assigned_id, input.type_code, input.issue_date],
        )
    }
}

/// Arguments of setDocumentProcuringProject. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentProcuringProjectInput<'a> {
    /// The id argument.
    pub id: &'a str,
    /// The name argument.
    pub name: &'a str,
}
impl Builder {
    /// Apply setDocumentProcuringProject to this invoice.
    pub fn set_document_procuring_project(
        &mut self,
        input: SetDocumentProcuringProjectInput<'_>,
    ) -> &mut Self {
        self.apply("setDocumentProcuringProject", &[input.id, input.name])
    }
}

/// Arguments of addDocumentUltimateCustomerOrderReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentUltimateCustomerOrderReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply addDocumentUltimateCustomerOrderReferencedDocument to this invoice.
    pub fn add_document_ultimate_customer_order_referenced_document(
        &mut self,
        input: AddDocumentUltimateCustomerOrderReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentUltimateCustomerOrderReferencedDocument",
            &[input.issuer_assigned_id, input.issue_date],
        )
    }
}
impl Builder {
    /// Apply setDocumentSupplyChainEvent to this invoice.
    pub fn set_document_supply_chain_event(&mut self, value: &str) -> &mut Self {
        self.apply("setDocumentSupplyChainEvent", &[value])
    }
}

/// Arguments of setDocumentDespatchAdviceReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentDespatchAdviceReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentDespatchAdviceReferencedDocument to this invoice.
    pub fn set_document_despatch_advice_referenced_document(
        &mut self,
        input: SetDocumentDespatchAdviceReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentDespatchAdviceReferencedDocument",
            &[input.issuer_assigned_id, input.issue_date],
        )
    }
}

/// Arguments of setDocumentReceivingAdviceReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentReceivingAdviceReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentReceivingAdviceReferencedDocument to this invoice.
    pub fn set_document_receiving_advice_referenced_document(
        &mut self,
        input: SetDocumentReceivingAdviceReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentReceivingAdviceReferencedDocument",
            &[input.issuer_assigned_id, input.issue_date],
        )
    }
}

/// Arguments of setDocumentDeliveryNoteReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentDeliveryNoteReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentDeliveryNoteReferencedDocument to this invoice.
    pub fn set_document_delivery_note_referenced_document(
        &mut self,
        input: SetDocumentDeliveryNoteReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentDeliveryNoteReferencedDocument",
            &[input.issuer_assigned_id, input.issue_date],
        )
    }
}

/// Arguments of addDocumentPaymentMean. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPaymentMeanInput<'a> {
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The information argument.
    pub information: &'a str,
    /// The cardType argument.
    pub card_type: &'a str,
    /// The cardId argument.
    pub card_id: &'a str,
    /// The cardHolderName argument.
    pub card_holder_name: &'a str,
    /// The buyerIban argument.
    pub buyer_iban: &'a str,
    /// The payeeIban argument.
    pub payee_iban: &'a str,
    /// The payeeAccountName argument.
    pub payee_account_name: &'a str,
    /// The payeePropId argument.
    pub payee_prop_id: &'a str,
    /// The payeeBic argument.
    pub payee_bic: &'a str,
}
impl Builder {
    /// Apply addDocumentPaymentMean to this invoice.
    pub fn add_document_payment_mean(&mut self, input: AddDocumentPaymentMeanInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentPaymentMean",
            &[
                input.type_code,
                input.information,
                input.card_type,
                input.card_id,
                input.card_holder_name,
                input.buyer_iban,
                input.payee_iban,
                input.payee_account_name,
                input.payee_prop_id,
                input.payee_bic,
            ],
        )
    }
}

/// Arguments of addDocumentPaymentMeanToCreditTransfer. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPaymentMeanToCreditTransferInput<'a> {
    /// The payeeIban argument.
    pub payee_iban: &'a str,
    /// The payeeAccountName argument.
    pub payee_account_name: &'a str,
    /// The payeePropId argument.
    pub payee_prop_id: &'a str,
    /// The payeeBic argument.
    pub payee_bic: &'a str,
    /// The paymentReference argument.
    pub payment_reference: &'a str,
}
impl Builder {
    /// Apply addDocumentPaymentMeanToCreditTransfer to this invoice.
    pub fn add_document_payment_mean_to_credit_transfer(
        &mut self,
        input: AddDocumentPaymentMeanToCreditTransferInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPaymentMeanToCreditTransfer",
            &[
                input.payee_iban,
                input.payee_account_name,
                input.payee_prop_id,
                input.payee_bic,
                input.payment_reference,
            ],
        )
    }
}

/// Arguments of addDocumentPaymentMeanToCreditTransferNonSepa. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPaymentMeanToCreditTransferNonSepaInput<'a> {
    /// The payeeIban argument.
    pub payee_iban: &'a str,
    /// The payeeAccountName argument.
    pub payee_account_name: &'a str,
    /// The payeePropId argument.
    pub payee_prop_id: &'a str,
    /// The payeeBic argument.
    pub payee_bic: &'a str,
    /// The paymentReference argument.
    pub payment_reference: &'a str,
}
impl Builder {
    /// Apply addDocumentPaymentMeanToCreditTransferNonSepa to this invoice.
    pub fn add_document_payment_mean_to_credit_transfer_non_sepa(
        &mut self,
        input: AddDocumentPaymentMeanToCreditTransferNonSepaInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPaymentMeanToCreditTransferNonSepa",
            &[
                input.payee_iban,
                input.payee_account_name,
                input.payee_prop_id,
                input.payee_bic,
                input.payment_reference,
            ],
        )
    }
}

/// Arguments of addDocumentPaymentMeanToDirectDebit. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPaymentMeanToDirectDebitInput<'a> {
    /// The buyerIban argument.
    pub buyer_iban: &'a str,
    /// The creditorReferenceID argument.
    pub creditor_reference_id: &'a str,
}
impl Builder {
    /// Apply addDocumentPaymentMeanToDirectDebit to this invoice.
    pub fn add_document_payment_mean_to_direct_debit(
        &mut self,
        input: AddDocumentPaymentMeanToDirectDebitInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPaymentMeanToDirectDebit",
            &[input.buyer_iban, input.creditor_reference_id],
        )
    }
}

/// Arguments of addDocumentPaymentMeanToDirectDebitNonSepa. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPaymentMeanToDirectDebitNonSepaInput<'a> {
    /// The buyerIban argument.
    pub buyer_iban: &'a str,
    /// The creditorReferenceID argument.
    pub creditor_reference_id: &'a str,
}
impl Builder {
    /// Apply addDocumentPaymentMeanToDirectDebitNonSepa to this invoice.
    pub fn add_document_payment_mean_to_direct_debit_non_sepa(
        &mut self,
        input: AddDocumentPaymentMeanToDirectDebitNonSepaInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPaymentMeanToDirectDebitNonSepa",
            &[input.buyer_iban, input.creditor_reference_id],
        )
    }
}

/// Arguments of addDocumentPaymentMeanToPaymentCard. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPaymentMeanToPaymentCardInput<'a> {
    /// The cardType argument.
    pub card_type: &'a str,
    /// The cardId argument.
    pub card_id: &'a str,
    /// The cardHolderName argument.
    pub card_holder_name: &'a str,
}
impl Builder {
    /// Apply addDocumentPaymentMeanToPaymentCard to this invoice.
    pub fn add_document_payment_mean_to_payment_card(
        &mut self,
        input: AddDocumentPaymentMeanToPaymentCardInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPaymentMeanToPaymentCard",
            &[input.card_type, input.card_id, input.card_holder_name],
        )
    }
}

/// Arguments of addDocumentTax. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentTaxInput<'a> {
    /// The categoryCode argument.
    pub category_code: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The basisAmount argument.
    pub basis_amount: &'a str,
    /// The calculatedAmount argument.
    pub calculated_amount: &'a str,
    /// The rateApplicablePercent argument.
    pub rate_applicable_percent: &'a str,
    /// The exemptionReason argument.
    pub exemption_reason: &'a str,
    /// The exemptionReasonCode argument.
    pub exemption_reason_code: &'a str,
    /// The lineTotalBasisAmount argument.
    pub line_total_basis_amount: &'a str,
    /// The allowanceChargeBasisAmount argument.
    pub allowance_charge_basis_amount: &'a str,
    /// The taxPointDate argument.
    pub tax_point_date: &'a str,
    /// The dueDateTypeCode argument.
    pub due_date_type_code: &'a str,
}
impl Builder {
    /// Apply addDocumentTax to this invoice.
    pub fn add_document_tax(&mut self, input: AddDocumentTaxInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentTax",
            &[
                input.category_code,
                input.type_code,
                input.basis_amount,
                input.calculated_amount,
                input.rate_applicable_percent,
                input.exemption_reason,
                input.exemption_reason_code,
                input.line_total_basis_amount,
                input.allowance_charge_basis_amount,
                input.tax_point_date,
                input.due_date_type_code,
            ],
        )
    }
}

/// Arguments of addDocumentTaxSimple. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentTaxSimpleInput<'a> {
    /// The categoryCode argument.
    pub category_code: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The basisAmount argument.
    pub basis_amount: &'a str,
    /// The calculatedAmount argument.
    pub calculated_amount: &'a str,
    /// The rateApplicablePercent argument.
    pub rate_applicable_percent: &'a str,
}
impl Builder {
    /// Apply addDocumentTaxSimple to this invoice.
    pub fn add_document_tax_simple(&mut self, input: AddDocumentTaxSimpleInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentTaxSimple",
            &[
                input.category_code,
                input.type_code,
                input.basis_amount,
                input.calculated_amount,
                input.rate_applicable_percent,
            ],
        )
    }
}

/// Arguments of setDocumentBillingPeriod. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentBillingPeriodInput<'a> {
    /// The startDate argument.
    pub start_date: &'a str,
    /// The endDate argument.
    pub end_date: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentBillingPeriod to this invoice.
    pub fn set_document_billing_period(&mut self, input: SetDocumentBillingPeriodInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentBillingPeriod",
            &[input.start_date, input.end_date, input.description],
        )
    }
}

/// Arguments of addDocumentAllowanceCharge. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentAllowanceChargeInput<'a> {
    /// The actualAmount argument.
    pub actual_amount: &'a str,
    /// The isCharge argument.
    pub is_charge: bool,
    /// The taxCategoryCode argument.
    pub tax_category_code: &'a str,
    /// The taxTypeCode argument.
    pub tax_type_code: &'a str,
    /// The rateApplicablePercent argument.
    pub rate_applicable_percent: &'a str,
    /// The sequence argument.
    pub sequence: &'a str,
    /// The calculationPercent argument.
    pub calculation_percent: &'a str,
    /// The basisAmount argument.
    pub basis_amount: &'a str,
    /// The basisQuantity argument.
    pub basis_quantity: &'a str,
    /// The basisQuantityUnitCode argument.
    pub basis_quantity_unit_code: &'a str,
    /// The reasonCode argument.
    pub reason_code: &'a str,
    /// The reason argument.
    pub reason: &'a str,
}
impl Builder {
    /// Apply addDocumentAllowanceCharge to this invoice.
    pub fn add_document_allowance_charge(&mut self, input: AddDocumentAllowanceChargeInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentAllowanceCharge",
            &[
                input.actual_amount,
                if input.is_charge { "true" } else { "false" },
                input.tax_category_code,
                input.tax_type_code,
                input.rate_applicable_percent,
                input.sequence,
                input.calculation_percent,
                input.basis_amount,
                input.basis_quantity,
                input.basis_quantity_unit_code,
                input.reason_code,
                input.reason,
            ],
        )
    }
}

/// Arguments of addDocumentPaymentTerm. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPaymentTermInput<'a> {
    /// The description argument.
    pub description: &'a str,
    /// The dueDate argument.
    pub due_date: &'a str,
    /// The directDebitMandateID argument.
    pub direct_debit_mandate_id: &'a str,
    /// The partialPaymentAmount argument.
    pub partial_payment_amount: &'a str,
}
impl Builder {
    /// Apply addDocumentPaymentTerm to this invoice.
    pub fn add_document_payment_term(&mut self, input: AddDocumentPaymentTermInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentPaymentTerm",
            &[
                input.description,
                input.due_date,
                input.direct_debit_mandate_id,
                input.partial_payment_amount,
            ],
        )
    }
}

/// Arguments of addDiscountTermsToPaymentTerms. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDiscountTermsToPaymentTermsInput<'a> {
    /// The calculationPercent argument.
    pub calculation_percent: &'a str,
    /// The basisDateTime argument.
    pub basis_date_time: &'a str,
    /// The basisPeriodMeasureValue argument.
    pub basis_period_measure_value: &'a str,
    /// The basisPeriodMeasureUnitCode argument.
    pub basis_period_measure_unit_code: &'a str,
    /// The basisAmount argument.
    pub basis_amount: &'a str,
    /// The actualDiscountAmount argument.
    pub actual_discount_amount: &'a str,
}
impl Builder {
    /// Apply addDiscountTermsToPaymentTerms to this invoice.
    pub fn add_discount_terms_to_payment_terms(
        &mut self,
        input: AddDiscountTermsToPaymentTermsInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDiscountTermsToPaymentTerms",
            &[
                input.calculation_percent,
                input.basis_date_time,
                input.basis_period_measure_value,
                input.basis_period_measure_unit_code,
                input.basis_amount,
                input.actual_discount_amount,
            ],
        )
    }
}

/// Arguments of addPenaltyTermsToPaymentTerms. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddPenaltyTermsToPaymentTermsInput<'a> {
    /// The calculationPercent argument.
    pub calculation_percent: &'a str,
    /// The basisDateTime argument.
    pub basis_date_time: &'a str,
    /// The basisPeriodMeasureValue argument.
    pub basis_period_measure_value: &'a str,
    /// The basisPeriodMeasureUnitCode argument.
    pub basis_period_measure_unit_code: &'a str,
    /// The basisAmount argument.
    pub basis_amount: &'a str,
    /// The actualPenaltyAmount argument.
    pub actual_penalty_amount: &'a str,
}
impl Builder {
    /// Apply addPenaltyTermsToPaymentTerms to this invoice.
    pub fn add_penalty_terms_to_payment_terms(
        &mut self,
        input: AddPenaltyTermsToPaymentTermsInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addPenaltyTermsToPaymentTerms",
            &[
                input.calculation_percent,
                input.basis_date_time,
                input.basis_period_measure_value,
                input.basis_period_measure_unit_code,
                input.basis_amount,
                input.actual_penalty_amount,
            ],
        )
    }
}

/// Arguments of addDocumentReceivableSpecifiedTradeAccountingAccount. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentReceivableSpecifiedTradeAccountingAccountInput<'a> {
    /// The id argument.
    pub id: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
}
impl Builder {
    /// Apply addDocumentReceivableSpecifiedTradeAccountingAccount to this invoice.
    pub fn add_document_receivable_specified_trade_accounting_account(
        &mut self,
        input: AddDocumentReceivableSpecifiedTradeAccountingAccountInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentReceivableSpecifiedTradeAccountingAccount",
            &[input.id, input.type_code],
        )
    }
}
impl Builder {
    /// Apply initDocumentSummation to this invoice.
    pub fn init_document_summation(&mut self) -> &mut Self {
        self.apply("initDocumentSummation", &[])
    }
}

/// Arguments of setDocumentSummation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentSummationInput<'a> {
    /// The grandTotalAmount argument.
    pub grand_total_amount: &'a str,
    /// The duePayableAmount argument.
    pub due_payable_amount: &'a str,
    /// The lineTotalAmount argument.
    pub line_total_amount: &'a str,
    /// The chargeTotalAmount argument.
    pub charge_total_amount: &'a str,
    /// The allowanceTotalAmount argument.
    pub allowance_total_amount: &'a str,
    /// The taxBasisTotalAmount argument.
    pub tax_basis_total_amount: &'a str,
    /// The taxTotalAmount argument.
    pub tax_total_amount: &'a str,
    /// The roundingAmount argument.
    pub rounding_amount: &'a str,
    /// The totalPrepaidAmount argument.
    pub total_prepaid_amount: &'a str,
}
impl Builder {
    /// Apply setDocumentSummation to this invoice.
    pub fn set_document_summation(&mut self, input: SetDocumentSummationInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentSummation",
            &[
                input.grand_total_amount,
                input.due_payable_amount,
                input.line_total_amount,
                input.charge_total_amount,
                input.allowance_total_amount,
                input.tax_basis_total_amount,
                input.tax_total_amount,
                input.rounding_amount,
                input.total_prepaid_amount,
            ],
        )
    }
}

/// Arguments of addNewPosition. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddNewPositionInput<'a> {
    /// The lineid argument.
    pub lineid: &'a str,
    /// The lineStatusCode argument.
    pub line_status_code: &'a str,
    /// The lineStatusReasonCode argument.
    pub line_status_reason_code: &'a str,
}
impl Builder {
    /// Apply addNewPosition to this invoice.
    pub fn add_new_position(&mut self, input: AddNewPositionInput<'_>) -> &mut Self {
        self.apply(
            "addNewPosition",
            &[
                input.lineid,
                input.line_status_code,
                input.line_status_reason_code,
            ],
        )
    }
}

/// Arguments of addNewTextPosition. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddNewTextPositionInput<'a> {
    /// The lineid argument.
    pub lineid: &'a str,
    /// The lineStatusCode argument.
    pub line_status_code: &'a str,
    /// The lineStatusReasonCode argument.
    pub line_status_reason_code: &'a str,
}
impl Builder {
    /// Apply addNewTextPosition to this invoice.
    pub fn add_new_text_position(&mut self, input: AddNewTextPositionInput<'_>) -> &mut Self {
        self.apply(
            "addNewTextPosition",
            &[
                input.lineid,
                input.line_status_code,
                input.line_status_reason_code,
            ],
        )
    }
}

/// Arguments of setDocumentPositionNote. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionNoteInput<'a> {
    /// The content argument.
    pub content: &'a str,
    /// The contentCode argument.
    pub content_code: &'a str,
    /// The subjectCode argument.
    pub subject_code: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionNote to this invoice.
    pub fn set_document_position_note(&mut self, input: SetDocumentPositionNoteInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentPositionNote",
            &[input.content, input.content_code, input.subject_code],
        )
    }
}

/// Arguments of setDocumentPositionProductDetails. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionProductDetailsInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The description argument.
    pub description: &'a str,
    /// The sellerAssignedID argument.
    pub seller_assigned_id: &'a str,
    /// The buyerAssignedID argument.
    pub buyer_assigned_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
    /// The globalID argument.
    pub global_id: &'a str,
    /// The industryAssignedID argument.
    pub industry_assigned_id: &'a str,
    /// The modelID argument.
    pub model_id: &'a str,
    /// The batchID argument.
    pub batch_id: &'a str,
    /// The brandName argument.
    pub brand_name: &'a str,
    /// The modelName argument.
    pub model_name: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionProductDetails to this invoice.
    pub fn set_document_position_product_details(
        &mut self,
        input: SetDocumentPositionProductDetailsInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionProductDetails",
            &[
                input.name,
                input.description,
                input.seller_assigned_id,
                input.buyer_assigned_id,
                input.global_idtype,
                input.global_id,
                input.industry_assigned_id,
                input.model_id,
                input.batch_id,
                input.brand_name,
                input.model_name,
            ],
        )
    }
}

/// Arguments of addDocumentPositionProductCharacteristic. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionProductCharacteristicInput<'a> {
    /// The description argument.
    pub description: &'a str,
    /// The value argument.
    pub value: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The valueMeasure argument.
    pub value_measure: &'a str,
    /// The valueMeasureUnitCode argument.
    pub value_measure_unit_code: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionProductCharacteristic to this invoice.
    pub fn add_document_position_product_characteristic(
        &mut self,
        input: AddDocumentPositionProductCharacteristicInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionProductCharacteristic",
            &[
                input.description,
                input.value,
                input.type_code,
                input.value_measure,
                input.value_measure_unit_code,
            ],
        )
    }
}

/// Arguments of addDocumentPositionProductClassification. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionProductClassificationInput<'a> {
    /// The classCode argument.
    pub class_code: &'a str,
    /// The className argument.
    pub class_name: &'a str,
    /// The listId argument.
    pub list_id: &'a str,
    /// The listVersionId argument.
    pub list_version_id: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionProductClassification to this invoice.
    pub fn add_document_position_product_classification(
        &mut self,
        input: AddDocumentPositionProductClassificationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionProductClassification",
            &[
                input.class_code,
                input.class_name,
                input.list_id,
                input.list_version_id,
            ],
        )
    }
}

/// Arguments of addDocumentPositionReferencedProduct. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionReferencedProductInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The description argument.
    pub description: &'a str,
    /// The sellerAssignedID argument.
    pub seller_assigned_id: &'a str,
    /// The buyerAssignedID argument.
    pub buyer_assigned_id: &'a str,
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
    /// The unitQuantity argument.
    pub unit_quantity: &'a str,
    /// The unitCode argument.
    pub unit_code: &'a str,
    /// The industryAssignedID argument.
    pub industry_assigned_id: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionReferencedProduct to this invoice.
    pub fn add_document_position_referenced_product(
        &mut self,
        input: AddDocumentPositionReferencedProductInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionReferencedProduct",
            &[
                input.name,
                input.description,
                input.seller_assigned_id,
                input.buyer_assigned_id,
                input.global_id,
                input.global_idtype,
                input.unit_quantity,
                input.unit_code,
                input.industry_assigned_id,
            ],
        )
    }
}
impl Builder {
    /// Apply setDocumentPositionProductOriginTradeCountry to this invoice.
    pub fn set_document_position_product_origin_trade_country(&mut self, value: &str) -> &mut Self {
        self.apply("setDocumentPositionProductOriginTradeCountry", &[value])
    }
}

/// Arguments of setDocumentPositionSellerOrderReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionSellerOrderReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The lineId argument.
    pub line_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionSellerOrderReferencedDocument to this invoice.
    pub fn set_document_position_seller_order_referenced_document(
        &mut self,
        input: SetDocumentPositionSellerOrderReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionSellerOrderReferencedDocument",
            &[input.issuer_assigned_id, input.line_id, input.issue_date],
        )
    }
}

/// Arguments of setDocumentPositionBuyerOrderReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionBuyerOrderReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The lineId argument.
    pub line_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionBuyerOrderReferencedDocument to this invoice.
    pub fn set_document_position_buyer_order_referenced_document(
        &mut self,
        input: SetDocumentPositionBuyerOrderReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionBuyerOrderReferencedDocument",
            &[input.issuer_assigned_id, input.line_id, input.issue_date],
        )
    }
}

/// Arguments of setDocumentPositionQuotationReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionQuotationReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The lineId argument.
    pub line_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionQuotationReferencedDocument to this invoice.
    pub fn set_document_position_quotation_referenced_document(
        &mut self,
        input: SetDocumentPositionQuotationReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionQuotationReferencedDocument",
            &[input.issuer_assigned_id, input.line_id, input.issue_date],
        )
    }
}

/// Arguments of setDocumentPositionContractReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionContractReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The lineId argument.
    pub line_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionContractReferencedDocument to this invoice.
    pub fn set_document_position_contract_referenced_document(
        &mut self,
        input: SetDocumentPositionContractReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionContractReferencedDocument",
            &[input.issuer_assigned_id, input.line_id, input.issue_date],
        )
    }
}

/// Arguments of addDocumentPositionAdditionalReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionAdditionalReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The uriId argument.
    pub uri_id: &'a str,
    /// The lineId argument.
    pub line_id: &'a str,
    /// The name argument.
    pub name: &'a str,
    /// The refTypeCode argument.
    pub ref_type_code: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
    /// The binaryDataFilename argument.
    pub binary_data_filename: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionAdditionalReferencedDocument to this invoice.
    pub fn add_document_position_additional_referenced_document(
        &mut self,
        input: AddDocumentPositionAdditionalReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionAdditionalReferencedDocument",
            &[
                input.issuer_assigned_id,
                input.type_code,
                input.uri_id,
                input.line_id,
                input.name,
                input.ref_type_code,
                input.issue_date,
                input.binary_data_filename,
            ],
        )
    }
}

/// Arguments of addDocumentPositionUltimateCustomerOrderReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionUltimateCustomerOrderReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The lineId argument.
    pub line_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionUltimateCustomerOrderReferencedDocument to this invoice.
    pub fn add_document_position_ultimate_customer_order_referenced_document(
        &mut self,
        input: AddDocumentPositionUltimateCustomerOrderReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionUltimateCustomerOrderReferencedDocument",
            &[input.issuer_assigned_id, input.line_id, input.issue_date],
        )
    }
}

/// Arguments of setDocumentPositionGrossPrice. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionGrossPriceInput<'a> {
    /// The amount argument.
    pub amount: &'a str,
    /// The basisQuantity argument.
    pub basis_quantity: &'a str,
    /// The basisQuantityUnitCode argument.
    pub basis_quantity_unit_code: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionGrossPrice to this invoice.
    pub fn set_document_position_gross_price(
        &mut self,
        input: SetDocumentPositionGrossPriceInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionGrossPrice",
            &[input.amount, input.basis_quantity, input.basis_quantity_unit_code],
        )
    }
}

/// Arguments of addDocumentPositionGrossPriceAllowanceCharge. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionGrossPriceAllowanceChargeInput<'a> {
    /// The actualAmount argument.
    pub actual_amount: &'a str,
    /// The isCharge argument.
    pub is_charge: bool,
    /// The calculationPercent argument.
    pub calculation_percent: &'a str,
    /// The basisAmount argument.
    pub basis_amount: &'a str,
    /// The reason argument.
    pub reason: &'a str,
    /// The taxTypeCode argument.
    pub tax_type_code: &'a str,
    /// The taxCategoryCode argument.
    pub tax_category_code: &'a str,
    /// The rateApplicablePercent argument.
    pub rate_applicable_percent: &'a str,
    /// The sequence argument.
    pub sequence: &'a str,
    /// The basisQuantity argument.
    pub basis_quantity: &'a str,
    /// The basisQuantityUnitCode argument.
    pub basis_quantity_unit_code: &'a str,
    /// The reasonCode argument.
    pub reason_code: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionGrossPriceAllowanceCharge to this invoice.
    pub fn add_document_position_gross_price_allowance_charge(
        &mut self,
        input: AddDocumentPositionGrossPriceAllowanceChargeInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionGrossPriceAllowanceCharge",
            &[
                input.actual_amount,
                if input.is_charge { "true" } else { "false" },
                input.calculation_percent,
                input.basis_amount,
                input.reason,
                input.tax_type_code,
                input.tax_category_code,
                input.rate_applicable_percent,
                input.sequence,
                input.basis_quantity,
                input.basis_quantity_unit_code,
                input.reason_code,
            ],
        )
    }
}

/// Arguments of setDocumentPositionNetPrice. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionNetPriceInput<'a> {
    /// The amount argument.
    pub amount: &'a str,
    /// The basisQuantity argument.
    pub basis_quantity: &'a str,
    /// The basisQuantityUnitCode argument.
    pub basis_quantity_unit_code: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionNetPrice to this invoice.
    pub fn set_document_position_net_price(
        &mut self,
        input: SetDocumentPositionNetPriceInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionNetPrice",
            &[input.amount, input.basis_quantity, input.basis_quantity_unit_code],
        )
    }
}

/// Arguments of setDocumentPositionNetPriceTax. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionNetPriceTaxInput<'a> {
    /// The categoryCode argument.
    pub category_code: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The rateApplicablePercent argument.
    pub rate_applicable_percent: &'a str,
    /// The calculatedAmount argument.
    pub calculated_amount: &'a str,
    /// The exemptionReason argument.
    pub exemption_reason: &'a str,
    /// The exemptionReasonCode argument.
    pub exemption_reason_code: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionNetPriceTax to this invoice.
    pub fn set_document_position_net_price_tax(
        &mut self,
        input: SetDocumentPositionNetPriceTaxInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionNetPriceTax",
            &[
                input.category_code,
                input.type_code,
                input.rate_applicable_percent,
                input.calculated_amount,
                input.exemption_reason,
                input.exemption_reason_code,
            ],
        )
    }
}

/// Arguments of setDocumentPositionQuantity. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionQuantityInput<'a> {
    /// The billedQuantity argument.
    pub billed_quantity: &'a str,
    /// The billedQuantityUnitCode argument.
    pub billed_quantity_unit_code: &'a str,
    /// The chargeFreeQuantity argument.
    pub charge_free_quantity: &'a str,
    /// The chargeFreeQuantityUnitCpde argument.
    pub charge_free_quantity_unit_cpde: &'a str,
    /// The packageQuantity argument.
    pub package_quantity: &'a str,
    /// The packageQuantityUnitCode argument.
    pub package_quantity_unit_code: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionQuantity to this invoice.
    pub fn set_document_position_quantity(
        &mut self,
        input: SetDocumentPositionQuantityInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionQuantity",
            &[
                input.billed_quantity,
                input.billed_quantity_unit_code,
                input.charge_free_quantity,
                input.charge_free_quantity_unit_cpde,
                input.package_quantity,
                input.package_quantity_unit_code,
            ],
        )
    }
}

/// Arguments of setDocumentPositionShipTo. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionShipToInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionShipTo to this invoice.
    pub fn set_document_position_ship_to(&mut self, input: SetDocumentPositionShipToInput<'_>) -> &mut Self {
        self.apply(
            "setDocumentPositionShipTo",
            &[input.name, input.id, input.description],
        )
    }
}

/// Arguments of addDocumentPositionShipToGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionShipToGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionShipToGlobalId to this invoice.
    pub fn add_document_position_ship_to_global_id(
        &mut self,
        input: AddDocumentPositionShipToGlobalIdInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionShipToGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentPositionShipToTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionShipToTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionShipToTaxRegistration to this invoice.
    pub fn add_document_position_ship_to_tax_registration(
        &mut self,
        input: AddDocumentPositionShipToTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionShipToTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}

/// Arguments of setDocumentPositionShipToAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionShipToAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionShipToAddress to this invoice.
    pub fn set_document_position_ship_to_address(
        &mut self,
        input: SetDocumentPositionShipToAddressInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionShipToAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentPositionShipToLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionShipToLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionShipToLegalOrganisation to this invoice.
    pub fn set_document_position_ship_to_legal_organisation(
        &mut self,
        input: SetDocumentPositionShipToLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionShipToLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentPositionShipToContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionShipToContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionShipToContact to this invoice.
    pub fn set_document_position_ship_to_contact(
        &mut self,
        input: SetDocumentPositionShipToContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionShipToContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentPositionShipToContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionShipToContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionShipToContact to this invoice.
    pub fn add_document_position_ship_to_contact(
        &mut self,
        input: AddDocumentPositionShipToContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionShipToContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of setDocumentPositionUltimateShipTo. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionUltimateShipToInput<'a> {
    /// The name argument.
    pub name: &'a str,
    /// The id argument.
    pub id: &'a str,
    /// The description argument.
    pub description: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionUltimateShipTo to this invoice.
    pub fn set_document_position_ultimate_ship_to(
        &mut self,
        input: SetDocumentPositionUltimateShipToInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionUltimateShipTo",
            &[input.name, input.id, input.description],
        )
    }
}

/// Arguments of addDocumentPositionUltimateShipToGlobalId. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionUltimateShipToGlobalIdInput<'a> {
    /// The globalID argument.
    pub global_id: &'a str,
    /// The globalIDType argument.
    pub global_idtype: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionUltimateShipToGlobalId to this invoice.
    pub fn add_document_position_ultimate_ship_to_global_id(
        &mut self,
        input: AddDocumentPositionUltimateShipToGlobalIdInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionUltimateShipToGlobalId",
            &[input.global_id, input.global_idtype],
        )
    }
}

/// Arguments of addDocumentPositionUltimateShipToTaxRegistration. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionUltimateShipToTaxRegistrationInput<'a> {
    /// The taxRegType argument.
    pub tax_reg_type: &'a str,
    /// The taxRegId argument.
    pub tax_reg_id: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionUltimateShipToTaxRegistration to this invoice.
    pub fn add_document_position_ultimate_ship_to_tax_registration(
        &mut self,
        input: AddDocumentPositionUltimateShipToTaxRegistrationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionUltimateShipToTaxRegistration",
            &[input.tax_reg_type, input.tax_reg_id],
        )
    }
}

/// Arguments of setDocumentPositionUltimateShipToAddress. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionUltimateShipToAddressInput<'a> {
    /// The lineOne argument.
    pub line_one: &'a str,
    /// The lineTwo argument.
    pub line_two: &'a str,
    /// The lineThree argument.
    pub line_three: &'a str,
    /// The postCode argument.
    pub post_code: &'a str,
    /// The city argument.
    pub city: &'a str,
    /// The country argument.
    pub country: &'a str,
    /// The subDivision argument.
    pub sub_division: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionUltimateShipToAddress to this invoice.
    pub fn set_document_position_ultimate_ship_to_address(
        &mut self,
        input: SetDocumentPositionUltimateShipToAddressInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionUltimateShipToAddress",
            &[
                input.line_one,
                input.line_two,
                input.line_three,
                input.post_code,
                input.city,
                input.country,
                input.sub_division,
            ],
        )
    }
}

/// Arguments of setDocumentPositionUltimateShipToLegalOrganisation. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionUltimateShipToLegalOrganisationInput<'a> {
    /// The legalOrgId argument.
    pub legal_org_id: &'a str,
    /// The legalOrgType argument.
    pub legal_org_type: &'a str,
    /// The legalOrgName argument.
    pub legal_org_name: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionUltimateShipToLegalOrganisation to this invoice.
    pub fn set_document_position_ultimate_ship_to_legal_organisation(
        &mut self,
        input: SetDocumentPositionUltimateShipToLegalOrganisationInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionUltimateShipToLegalOrganisation",
            &[input.legal_org_id, input.legal_org_type, input.legal_org_name],
        )
    }
}

/// Arguments of setDocumentPositionUltimateShipToContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionUltimateShipToContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionUltimateShipToContact to this invoice.
    pub fn set_document_position_ultimate_ship_to_contact(
        &mut self,
        input: SetDocumentPositionUltimateShipToContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionUltimateShipToContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}

/// Arguments of addDocumentPositionUltimateShipToContact. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionUltimateShipToContactInput<'a> {
    /// The contactPersonName argument.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName argument.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo argument.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo argument.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress argument.
    pub contact_email_address: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionUltimateShipToContact to this invoice.
    pub fn add_document_position_ultimate_ship_to_contact(
        &mut self,
        input: AddDocumentPositionUltimateShipToContactInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionUltimateShipToContact",
            &[
                input.contact_person_name,
                input.contact_department_name,
                input.contact_phone_no,
                input.contact_fax_no,
                input.contact_email_address,
            ],
        )
    }
}
impl Builder {
    /// Apply setDocumentPositionSupplyChainEvent to this invoice.
    pub fn set_document_position_supply_chain_event(&mut self, value: &str) -> &mut Self {
        self.apply("setDocumentPositionSupplyChainEvent", &[value])
    }
}

/// Arguments of setDocumentPositionDespatchAdviceReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionDespatchAdviceReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The lineId argument.
    pub line_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionDespatchAdviceReferencedDocument to this invoice.
    pub fn set_document_position_despatch_advice_referenced_document(
        &mut self,
        input: SetDocumentPositionDespatchAdviceReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionDespatchAdviceReferencedDocument",
            &[input.issuer_assigned_id, input.line_id, input.issue_date],
        )
    }
}

/// Arguments of setDocumentPositionReceivingAdviceReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionReceivingAdviceReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The lineId argument.
    pub line_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionReceivingAdviceReferencedDocument to this invoice.
    pub fn set_document_position_receiving_advice_referenced_document(
        &mut self,
        input: SetDocumentPositionReceivingAdviceReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionReceivingAdviceReferencedDocument",
            &[input.issuer_assigned_id, input.line_id, input.issue_date],
        )
    }
}

/// Arguments of setDocumentPositionDeliveryNoteReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionDeliveryNoteReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The lineId argument.
    pub line_id: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionDeliveryNoteReferencedDocument to this invoice.
    pub fn set_document_position_delivery_note_referenced_document(
        &mut self,
        input: SetDocumentPositionDeliveryNoteReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionDeliveryNoteReferencedDocument",
            &[input.issuer_assigned_id, input.line_id, input.issue_date],
        )
    }
}

/// Arguments of addDocumentPositionTax. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionTaxInput<'a> {
    /// The categoryCode argument.
    pub category_code: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The rateApplicablePercent argument.
    pub rate_applicable_percent: &'a str,
    /// The calculatedAmount argument.
    pub calculated_amount: &'a str,
    /// The exemptionReason argument.
    pub exemption_reason: &'a str,
    /// The exemptionReasonCode argument.
    pub exemption_reason_code: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionTax to this invoice.
    pub fn add_document_position_tax(&mut self, input: AddDocumentPositionTaxInput<'_>) -> &mut Self {
        self.apply(
            "addDocumentPositionTax",
            &[
                input.category_code,
                input.type_code,
                input.rate_applicable_percent,
                input.calculated_amount,
                input.exemption_reason,
                input.exemption_reason_code,
            ],
        )
    }
}

/// Arguments of setDocumentPositionBillingPeriod. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionBillingPeriodInput<'a> {
    /// The startDate argument.
    pub start_date: &'a str,
    /// The endDate argument.
    pub end_date: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionBillingPeriod to this invoice.
    pub fn set_document_position_billing_period(
        &mut self,
        input: SetDocumentPositionBillingPeriodInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionBillingPeriod",
            &[input.start_date, input.end_date],
        )
    }
}

/// Arguments of addDocumentPositionAllowanceCharge. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionAllowanceChargeInput<'a> {
    /// The actualAmount argument.
    pub actual_amount: &'a str,
    /// The isCharge argument.
    pub is_charge: bool,
    /// The calculationPercent argument.
    pub calculation_percent: &'a str,
    /// The basisAmount argument.
    pub basis_amount: &'a str,
    /// The reasonCode argument.
    pub reason_code: &'a str,
    /// The reason argument.
    pub reason: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionAllowanceCharge to this invoice.
    pub fn add_document_position_allowance_charge(
        &mut self,
        input: AddDocumentPositionAllowanceChargeInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionAllowanceCharge",
            &[
                input.actual_amount,
                if input.is_charge { "true" } else { "false" },
                input.calculation_percent,
                input.basis_amount,
                input.reason_code,
                input.reason,
            ],
        )
    }
}
impl Builder {
    /// Apply setDocumentPositionLineSummation to this invoice.
    pub fn set_document_position_line_summation(&mut self, value: &str) -> &mut Self {
        self.apply("setDocumentPositionLineSummation", &[value])
    }
}

/// Arguments of setDocumentPositionLineSummationExt. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct SetDocumentPositionLineSummationExtInput<'a> {
    /// The lineTotalAmount argument.
    pub line_total_amount: &'a str,
    /// The chargeTotalAmount argument.
    pub charge_total_amount: &'a str,
    /// The allowanceTotalAmount argument.
    pub allowance_total_amount: &'a str,
    /// The taxTotalAmount argument.
    pub tax_total_amount: &'a str,
    /// The grandTotalAmount argument.
    pub grand_total_amount: &'a str,
    /// The totalAllowanceChargeAmount argument.
    pub total_allowance_charge_amount: &'a str,
}
impl Builder {
    /// Apply setDocumentPositionLineSummationExt to this invoice.
    pub fn set_document_position_line_summation_ext(
        &mut self,
        input: SetDocumentPositionLineSummationExtInput<'_>,
    ) -> &mut Self {
        self.apply(
            "setDocumentPositionLineSummationExt",
            &[
                input.line_total_amount,
                input.charge_total_amount,
                input.allowance_total_amount,
                input.tax_total_amount,
                input.grand_total_amount,
                input.total_allowance_charge_amount,
            ],
        )
    }
}

/// Arguments of addDocumentPositionInvoiceReferencedDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionInvoiceReferencedDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The lineid argument.
    pub lineid: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The issueDate argument.
    pub issue_date: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionInvoiceReferencedDocument to this invoice.
    pub fn add_document_position_invoice_referenced_document(
        &mut self,
        input: AddDocumentPositionInvoiceReferencedDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionInvoiceReferencedDocument",
            &[
                input.issuer_assigned_id,
                input.lineid,
                input.type_code,
                input.issue_date,
            ],
        )
    }
}

/// Arguments of addDocumentPositionAdditionalReferencedDocumentObj. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionAdditionalReferencedDocumentObjInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The refTypeCode argument.
    pub ref_type_code: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionAdditionalReferencedDocumentObj to this invoice.
    pub fn add_document_position_additional_referenced_document_obj(
        &mut self,
        input: AddDocumentPositionAdditionalReferencedDocumentObjInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionAdditionalReferencedDocumentObj",
            &[input.issuer_assigned_id, input.type_code, input.ref_type_code],
        )
    }
}

/// Arguments of addDocumentPositionAdditionalReferencedObjDocument. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionAdditionalReferencedObjDocumentInput<'a> {
    /// The issuerAssignedId argument.
    pub issuer_assigned_id: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
    /// The refTypeCode argument.
    pub ref_type_code: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionAdditionalReferencedObjDocument to this invoice.
    pub fn add_document_position_additional_referenced_obj_document(
        &mut self,
        input: AddDocumentPositionAdditionalReferencedObjDocumentInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionAdditionalReferencedObjDocument",
            &[input.issuer_assigned_id, input.type_code, input.ref_type_code],
        )
    }
}

/// Arguments of addDocumentPositionReceivableSpecifiedTradeAccountingAccount. Use decimal strings and YYYY-MM-DD dates.
#[derive(Default)]
pub struct AddDocumentPositionReceivableSpecifiedTradeAccountingAccountInput<'a> {
    /// The id argument.
    pub id: &'a str,
    /// The typeCode argument.
    pub type_code: &'a str,
}
impl Builder {
    /// Apply addDocumentPositionReceivableSpecifiedTradeAccountingAccount to this invoice.
    pub fn add_document_position_receivable_specified_trade_accounting_account(
        &mut self,
        input: AddDocumentPositionReceivableSpecifiedTradeAccountingAccountInput<'_>,
    ) -> &mut Self {
        self.apply(
            "addDocumentPositionReceivableSpecifiedTradeAccountingAccount",
            &[input.id, input.type_code],
        )
    }
}
