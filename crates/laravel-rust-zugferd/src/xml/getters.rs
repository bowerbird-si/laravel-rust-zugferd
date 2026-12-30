// Generated from the MIT-licensed ZugferdDocumentReader field paths.
use super::{Document, Element};

/// Fields of getDocumentInformation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInformation<'a> {
    /// The documentNo field.
    pub document_no: &'a str,
    /// The documentTypeCode field.
    pub document_type_code: &'a str,
    /// Raw date text. Use issue_date() for the format (102 for YYYYMMDD).
    pub document_date: &'a str,
    /// The invoiceCurrency field.
    pub invoice_currency: &'a str,
    /// The taxCurrency field.
    pub tax_currency: &'a str,
    /// The documentName field.
    pub document_name: &'a str,
    /// The documentLanguage field.
    pub document_language: &'a str,
    /// The effectiveSpecifiedPeriod field.
    pub effective_specified_period: &'a str,
}
impl Document {
    /// Read getDocumentInformation in document order.
    pub fn get_document_information(&self) -> DocumentInformation<'_> {
        let x = Element(&self.root);
        DocumentInformation {
            document_no: x.scalar("ExchangedDocument/ID"),
            document_type_code: x.scalar("ExchangedDocument/TypeCode"),
            document_date: x.scalar("ExchangedDocument/IssueDateTime/DateTimeString"),
            invoice_currency: x
                .scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceCurrencyCode"),
            tax_currency: x
                .scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/TaxCurrencyCode"),
            document_name: x.scalar("ExchangedDocument/Name"),
            document_language: x.scalar("ExchangedDocument/LanguageID"),
            effective_specified_period: x
                .scalar("ExchangedDocument/EffectiveSpecifiedPeriod/CompleteDateTime/DateTimeString"),
        }
    }
}

/// Fields of getDocumentBusinessProcess. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBusinessProcess<'a> {
    /// The businessProcess field.
    pub business_process: &'a str,
}
impl Document {
    /// Read getDocumentBusinessProcess in document order.
    pub fn get_document_business_process(&self) -> DocumentBusinessProcess<'_> {
        let x = Element(&self.root);
        DocumentBusinessProcess {
            business_process: x
                .scalar("ExchangedDocumentContext/BusinessProcessSpecifiedDocumentContextParameter/ID"),
        }
    }
}

/// Fields of getDocumentForeignCurrency. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentForeignCurrency<'a> {
    /// The foreignCurrencyCode field.
    pub foreign_currency_code: &'a str,
    /// The foreignTaxAmount field.
    pub foreign_tax_amount: &'a str,
    /// The exchangeRate field.
    pub exchange_rate: &'a str,
}
impl Document {
    /// Read getDocumentForeignCurrency in document order.
    pub fn get_document_foreign_currency(&self) -> DocumentForeignCurrency<'_> {
        let x = Element(&self.root);
        DocumentForeignCurrency{
foreign_currency_code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/TaxCurrencyCode"),
foreign_tax_amount:x.scalar("foreignTax"),
exchange_rate:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/TaxApplicableTradeCurrencyExchange/ConversionRate"),
}
    }
}

/// Fields of getDocumentGeneralPaymentInformation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentGeneralPaymentInformation<'a> {
    /// The creditorReferenceID field.
    pub creditor_reference_id: &'a str,
    /// The paymentReference field.
    pub payment_reference: &'a str,
}
impl Document {
    /// Read getDocumentGeneralPaymentInformation in document order.
    pub fn get_document_general_payment_information(&self) -> DocumentGeneralPaymentInformation<'_> {
        let x = Element(&self.root);
        DocumentGeneralPaymentInformation {
            creditor_reference_id: x
                .scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/CreditorReferenceID"),
            payment_reference: x
                .scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PaymentReference"),
        }
    }
}

/// Fields of getDocumentBuyerReference. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerReference<'a> {
    /// The buyerReference field.
    pub buyer_reference: &'a str,
}
impl Document {
    /// Read getDocumentBuyerReference in document order.
    pub fn get_document_buyer_reference(&self) -> DocumentBuyerReference<'_> {
        let x = Element(&self.root);
        DocumentBuyerReference {
            buyer_reference: x
                .scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerReference"),
        }
    }
}

/// Fields of getDocumentRoutingId. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentRoutingId<'a> {
    /// The routingId field.
    pub routing_id: &'a str,
}
impl Document {
    /// Read getDocumentRoutingId in document order.
    pub fn get_document_routing_id(&self) -> DocumentRoutingId<'_> {
        let x = Element(&self.root);
        DocumentRoutingId {
            routing_id: x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerReference"),
        }
    }
}

/// Fields of getIsDocumentCopy. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct IsDocumentCopy<'a> {
    /// The copyIndicator field.
    pub copy_indicator: &'a str,
}
impl Document {
    /// Read getIsDocumentCopy in document order.
    pub fn get_is_document_copy(&self) -> IsDocumentCopy<'_> {
        let x = Element(&self.root);
        IsDocumentCopy {
            copy_indicator: x.scalar("ExchangedDocument/CopyIndicator/Indicator"),
        }
    }
}

/// Fields of getIsTestDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct IsTestDocument<'a> {
    /// The testDocumentIndicator field.
    pub test_document_indicator: &'a str,
}
impl Document {
    /// Read getIsTestDocument in document order.
    pub fn get_is_test_document(&self) -> IsTestDocument<'_> {
        let x = Element(&self.root);
        IsTestDocument {
            test_document_indicator: x.scalar("ExchangedDocumentContext/TestIndicator/Indicator"),
        }
    }
}

/// Fields of getDocumentNotes. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentNotes<'a> {
    /// The contentcode field.
    pub contentcode: &'a str,
    /// The subjectcode field.
    pub subjectcode: &'a str,
    /// The content field.
    pub content: &'a str,
}
impl Document {
    /// Read getDocumentNotes in document order.
    pub fn get_document_notes(&self) -> Vec<DocumentNotes<'_>> {
        Element(&self.root)
            .all("ExchangedDocument/IncludedNote")
            .into_iter()
            .map(|x| DocumentNotes {
                contentcode: x.scalar("ContentCode"),
                subjectcode: x.scalar("SubjectCode"),
                content: x.scalar("Content"),
            })
            .collect()
    }
}

/// Fields of getDocumentSeller. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSeller<'a> {
    /// The name field.
    pub name: &'a str,
    /// The id field.
    pub id: Vec<&'a str>,
    /// The description field.
    pub description: &'a str,
}
impl Document {
    /// Read getDocumentSeller in document order.
    pub fn get_document_seller(&self) -> DocumentSeller<'_> {
        let x = Element(&self.root);
        DocumentSeller {
            name: x
                .scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/Name"),
            id: x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/ID"),
            description: x.scalar(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/Description",
            ),
        }
    }
}

/// Fields of getDocumentSellerGlobalId. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerGlobalId<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentSellerGlobalId in document order.
    pub fn get_document_seller_global_id(&self) -> Vec<DocumentSellerGlobalId<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/GlobalID")
            .into_iter()
            .map(|x| DocumentSellerGlobalId {
                scheme_id: x.scalar("@schemeID"),
                identifier: x.scalar(""),
            })
            .collect()
    }
}

/// Fields of getDocumentSellerTaxRegistration. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerTaxRegistration<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentSellerTaxRegistration in document order.
    pub fn get_document_seller_tax_registration(&self) -> Vec<DocumentSellerTaxRegistration<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/SpecifiedTaxRegistration").into_iter().map(|x|DocumentSellerTaxRegistration{
scheme_id:x.scalar("ID/@schemeID"),
identifier:x.scalar("ID"),
}).collect()
    }
}

/// Fields of getDocumentSellerAddress. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerAddress<'a> {
    /// The lineOne field.
    pub line_one: &'a str,
    /// The lineTwo field.
    pub line_two: &'a str,
    /// The lineThree field.
    pub line_three: &'a str,
    /// The postCode field.
    pub post_code: &'a str,
    /// The city field.
    pub city: &'a str,
    /// The country field.
    pub country: &'a str,
    /// The subDivision field.
    pub sub_division: Vec<&'a str>,
}
impl Document {
    /// Read getDocumentSellerAddress in document order.
    pub fn get_document_seller_address(&self) -> DocumentSellerAddress<'_> {
        let x = Element(&self.root);
        DocumentSellerAddress{
line_one:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/PostalTradeAddress/LineOne"),
line_two:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/PostalTradeAddress/LineTwo"),
line_three:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/PostalTradeAddress/LineThree"),
post_code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/PostalTradeAddress/PostcodeCode"),
city:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/PostalTradeAddress/CityName"),
country:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/PostalTradeAddress/CountryID"),
sub_division:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/PostalTradeAddress/CountrySubDivisionName"),
}
    }
}

/// Fields of getDocumentSellerLegalOrganisation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerLegalOrganisation<'a> {
    /// The legalOrgId field.
    pub legal_org_id: &'a str,
    /// The legalOrgType field.
    pub legal_org_type: &'a str,
    /// The legalOrgName field.
    pub legal_org_name: &'a str,
}
impl Document {
    /// Read getDocumentSellerLegalOrganisation in document order.
    pub fn get_document_seller_legal_organisation(&self) -> DocumentSellerLegalOrganisation<'_> {
        let x = Element(&self.root);
        DocumentSellerLegalOrganisation{
legal_org_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/SpecifiedLegalOrganization/ID"),
legal_org_type:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/SpecifiedLegalOrganization/ID/@schemeID"),
legal_org_name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/SpecifiedLegalOrganization/TradingBusinessName"),
}
    }
}

/// Fields of getDocumentSellerContact. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerContact<'a> {
    /// The contactPersonname field.
    pub contact_personname: &'a str,
    /// The contactDepartmentname field.
    pub contact_departmentname: &'a str,
    /// The contactPhoneNo field.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo field.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress field.
    pub contact_email_address: &'a str,
}
impl Document {
    /// Read getDocumentSellerContact in document order.
    pub fn get_document_seller_contact(&self) -> Vec<DocumentSellerContact<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/DefinedTradeContact").into_iter().map(|x|DocumentSellerContact{
contact_personname:x.scalar("PersonName"),
contact_departmentname:x.scalar("DepartmentName"),
contact_phone_no:x.scalar("TelephoneUniversalCommunication/CompleteNumber"),
contact_fax_no:x.scalar("FaxUniversalCommunication/CompleteNumber"),
contact_email_address:x.scalar("EmailURIUniversalCommunication/URIID"),
}).collect()
    }
}

/// Fields of getDocumentSellerCommunication. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerCommunication<'a> {
    /// The uriScheme field.
    pub uri_scheme: &'a str,
    /// The uri field.
    pub uri: &'a str,
}
impl Document {
    /// Read getDocumentSellerCommunication in document order.
    pub fn get_document_seller_communication(&self) -> DocumentSellerCommunication<'_> {
        let x = Element(&self.root);
        DocumentSellerCommunication{
uri_scheme:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/URIUniversalCommunication/URIID/@schemeID"),
uri:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTradeParty/URIUniversalCommunication/URIID"),
}
    }
}

/// Fields of getDocumentBuyer. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyer<'a> {
    /// The name field.
    pub name: &'a str,
    /// The id field.
    pub id: Vec<&'a str>,
    /// The description field.
    pub description: &'a str,
}
impl Document {
    /// Read getDocumentBuyer in document order.
    pub fn get_document_buyer(&self) -> DocumentBuyer<'_> {
        let x = Element(&self.root);
        DocumentBuyer {
            name: x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/Name"),
            id: x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/ID"),
            description: x.scalar(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/Description",
            ),
        }
    }
}

/// Fields of getDocumentBuyerGlobalId. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerGlobalId<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentBuyerGlobalId in document order.
    pub fn get_document_buyer_global_id(&self) -> Vec<DocumentBuyerGlobalId<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/GlobalID")
            .into_iter()
            .map(|x| DocumentBuyerGlobalId {
                scheme_id: x.scalar("@schemeID"),
                identifier: x.scalar(""),
            })
            .collect()
    }
}

/// Fields of getDocumentBuyerTaxRegistration. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerTaxRegistration<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentBuyerTaxRegistration in document order.
    pub fn get_document_buyer_tax_registration(&self) -> Vec<DocumentBuyerTaxRegistration<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/SpecifiedTaxRegistration").into_iter().map(|x|DocumentBuyerTaxRegistration{
scheme_id:x.scalar("ID/@schemeID"),
identifier:x.scalar("ID"),
}).collect()
    }
}

/// Fields of getDocumentBuyerAddress. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerAddress<'a> {
    /// The lineOne field.
    pub line_one: &'a str,
    /// The lineTwo field.
    pub line_two: &'a str,
    /// The lineThree field.
    pub line_three: &'a str,
    /// The postCode field.
    pub post_code: &'a str,
    /// The city field.
    pub city: &'a str,
    /// The country field.
    pub country: &'a str,
    /// The subDivision field.
    pub sub_division: Vec<&'a str>,
}
impl Document {
    /// Read getDocumentBuyerAddress in document order.
    pub fn get_document_buyer_address(&self) -> DocumentBuyerAddress<'_> {
        let x = Element(&self.root);
        DocumentBuyerAddress{
line_one:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/PostalTradeAddress/LineOne"),
line_two:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/PostalTradeAddress/LineTwo"),
line_three:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/PostalTradeAddress/LineThree"),
post_code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/PostalTradeAddress/PostcodeCode"),
city:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/PostalTradeAddress/CityName"),
country:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/PostalTradeAddress/CountryID"),
sub_division:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/PostalTradeAddress/CountrySubDivisionName"),
}
    }
}

/// Fields of getDocumentBuyerLegalOrganisation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerLegalOrganisation<'a> {
    /// The legalOrgId field.
    pub legal_org_id: &'a str,
    /// The legalOrgType field.
    pub legal_org_type: &'a str,
    /// The legalOrgName field.
    pub legal_org_name: &'a str,
}
impl Document {
    /// Read getDocumentBuyerLegalOrganisation in document order.
    pub fn get_document_buyer_legal_organisation(&self) -> DocumentBuyerLegalOrganisation<'_> {
        let x = Element(&self.root);
        DocumentBuyerLegalOrganisation{
legal_org_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/SpecifiedLegalOrganization/ID"),
legal_org_type:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/SpecifiedLegalOrganization/ID/@schemeID"),
legal_org_name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/SpecifiedLegalOrganization/TradingBusinessName"),
}
    }
}

/// Fields of getDocumentBuyerContact. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerContact<'a> {
    /// The contactPersonName field.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName field.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo field.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo field.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress field.
    pub contact_email_address: &'a str,
}
impl Document {
    /// Read getDocumentBuyerContact in document order.
    pub fn get_document_buyer_contact(&self) -> Vec<DocumentBuyerContact<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/DefinedTradeContact").into_iter().map(|x|DocumentBuyerContact{
contact_person_name:x.scalar("PersonName"),
contact_department_name:x.scalar("DepartmentName"),
contact_phone_no:x.scalar("TelephoneUniversalCommunication/CompleteNumber"),
contact_fax_no:x.scalar("FaxUniversalCommunication/CompleteNumber"),
contact_email_address:x.scalar("EmailURIUniversalCommunication/URIID"),
}).collect()
    }
}

/// Fields of getDocumentBuyerCommunication. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerCommunication<'a> {
    /// The uriScheme field.
    pub uri_scheme: &'a str,
    /// The uri field.
    pub uri: &'a str,
}
impl Document {
    /// Read getDocumentBuyerCommunication in document order.
    pub fn get_document_buyer_communication(&self) -> DocumentBuyerCommunication<'_> {
        let x = Element(&self.root);
        DocumentBuyerCommunication{
uri_scheme:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/URIUniversalCommunication/URIID/@schemeID"),
uri:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTradeParty/URIUniversalCommunication/URIID"),
}
    }
}

/// Fields of getDocumentSellerTaxRepresentative. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerTaxRepresentative<'a> {
    /// The name field.
    pub name: &'a str,
    /// The id field.
    pub id: Vec<&'a str>,
    /// The description field.
    pub description: &'a str,
}
impl Document {
    /// Read getDocumentSellerTaxRepresentative in document order.
    pub fn get_document_seller_tax_representative(&self) -> DocumentSellerTaxRepresentative<'_> {
        let x = Element(&self.root);
        DocumentSellerTaxRepresentative{
name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/Name"),
id:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/ID"),
description:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/Description"),
}
    }
}

/// Fields of getDocumentSellerTaxRepresentativeGlobalId. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerTaxRepresentativeGlobalId<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentSellerTaxRepresentativeGlobalId in document order.
    pub fn get_document_seller_tax_representative_global_id(
        &self,
    ) -> Vec<DocumentSellerTaxRepresentativeGlobalId<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/GlobalID").into_iter().map(|x|DocumentSellerTaxRepresentativeGlobalId{
scheme_id:x.scalar("@schemeID"),
identifier:x.scalar(""),
}).collect()
    }
}

/// Fields of getDocumentSellerTaxRepresentativeTaxRegistration. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerTaxRepresentativeTaxRegistration<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentSellerTaxRepresentativeTaxRegistration in document order.
    pub fn get_document_seller_tax_representative_tax_registration(
        &self,
    ) -> Vec<DocumentSellerTaxRepresentativeTaxRegistration<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/SpecifiedTaxRegistration").into_iter().map(|x|DocumentSellerTaxRepresentativeTaxRegistration{
scheme_id:x.scalar("ID/@schemeID"),
identifier:x.scalar("ID"),
}).collect()
    }
}

/// Fields of getDocumentSellerTaxRepresentativeAddress. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerTaxRepresentativeAddress<'a> {
    /// The lineOne field.
    pub line_one: &'a str,
    /// The lineTwo field.
    pub line_two: &'a str,
    /// The lineThree field.
    pub line_three: &'a str,
    /// The postCode field.
    pub post_code: &'a str,
    /// The city field.
    pub city: &'a str,
    /// The country field.
    pub country: &'a str,
    /// The subDivision field.
    pub sub_division: Vec<&'a str>,
}
impl Document {
    /// Read getDocumentSellerTaxRepresentativeAddress in document order.
    pub fn get_document_seller_tax_representative_address(
        &self,
    ) -> DocumentSellerTaxRepresentativeAddress<'_> {
        let x = Element(&self.root);
        DocumentSellerTaxRepresentativeAddress{
line_one:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/PostalTradeAddress/LineOne"),
line_two:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/PostalTradeAddress/LineTwo"),
line_three:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/PostalTradeAddress/LineThree"),
post_code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/PostalTradeAddress/PostcodeCode"),
city:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/PostalTradeAddress/CityName"),
country:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/PostalTradeAddress/CountryID"),
sub_division:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/PostalTradeAddress/CountrySubDivisionName"),
}
    }
}

/// Fields of getDocumentSellerTaxRepresentativeLegalOrganisation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerTaxRepresentativeLegalOrganisation<'a> {
    /// The legalOrgId field.
    pub legal_org_id: &'a str,
    /// The legalOrgType field.
    pub legal_org_type: &'a str,
    /// The legalOrgName field.
    pub legal_org_name: &'a str,
}
impl Document {
    /// Read getDocumentSellerTaxRepresentativeLegalOrganisation in document order.
    pub fn get_document_seller_tax_representative_legal_organisation(
        &self,
    ) -> DocumentSellerTaxRepresentativeLegalOrganisation<'_> {
        let x = Element(&self.root);
        DocumentSellerTaxRepresentativeLegalOrganisation{
legal_org_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/SpecifiedLegalOrganization/ID"),
legal_org_type:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/SpecifiedLegalOrganization/ID/@schemeID"),
legal_org_name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/SpecifiedLegalOrganization/TradingBusinessName"),
}
    }
}

/// Fields of getDocumentSellerTaxRepresentativeContact. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerTaxRepresentativeContact<'a> {
    /// The contactPersonName field.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName field.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo field.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo field.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress field.
    pub contact_email_address: &'a str,
}
impl Document {
    /// Read getDocumentSellerTaxRepresentativeContact in document order.
    pub fn get_document_seller_tax_representative_contact(
        &self,
    ) -> Vec<DocumentSellerTaxRepresentativeContact<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerTaxRepresentativeTradeParty/DefinedTradeContact").into_iter().map(|x|DocumentSellerTaxRepresentativeContact{
contact_person_name:x.scalar("PersonName"),
contact_department_name:x.scalar("DepartmentName"),
contact_phone_no:x.scalar("TelephoneUniversalCommunication/CompleteNumber"),
contact_fax_no:x.scalar("FaxUniversalCommunication/CompleteNumber"),
contact_email_address:x.scalar("EmailURIUniversalCommunication/URIID"),
}).collect()
    }
}

/// Fields of getDocumentBuyerTaxRepresentative. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerTaxRepresentative<'a> {
    /// The name field.
    pub name: &'a str,
    /// The id field.
    pub id: Vec<&'a str>,
    /// The description field.
    pub description: &'a str,
}
impl Document {
    /// Read getDocumentBuyerTaxRepresentative in document order.
    pub fn get_document_buyer_tax_representative(&self) -> DocumentBuyerTaxRepresentative<'_> {
        let x = Element(&self.root);
        DocumentBuyerTaxRepresentative{
name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/Name"),
id:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/ID"),
description:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/Description"),
}
    }
}

/// Fields of getDocumentBuyerTaxRepresentativeGlobalId. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerTaxRepresentativeGlobalId<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentBuyerTaxRepresentativeGlobalId in document order.
    pub fn get_document_buyer_tax_representative_global_id(
        &self,
    ) -> Vec<DocumentBuyerTaxRepresentativeGlobalId<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/GlobalID").into_iter().map(|x|DocumentBuyerTaxRepresentativeGlobalId{
scheme_id:x.scalar("@schemeID"),
identifier:x.scalar(""),
}).collect()
    }
}

/// Fields of getDocumentBuyerTaxRepresentativeTaxRegistration. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerTaxRepresentativeTaxRegistration<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentBuyerTaxRepresentativeTaxRegistration in document order.
    pub fn get_document_buyer_tax_representative_tax_registration(
        &self,
    ) -> Vec<DocumentBuyerTaxRepresentativeTaxRegistration<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/SpecifiedTaxRegistration").into_iter().map(|x|DocumentBuyerTaxRepresentativeTaxRegistration{
scheme_id:x.scalar("ID/@schemeID"),
identifier:x.scalar("ID"),
}).collect()
    }
}

/// Fields of getDocumentBuyerTaxRepresentativeAddress. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerTaxRepresentativeAddress<'a> {
    /// The lineOne field.
    pub line_one: &'a str,
    /// The lineTwo field.
    pub line_two: &'a str,
    /// The lineThree field.
    pub line_three: &'a str,
    /// The postCode field.
    pub post_code: &'a str,
    /// The city field.
    pub city: &'a str,
    /// The country field.
    pub country: &'a str,
    /// The subDivision field.
    pub sub_division: Vec<&'a str>,
}
impl Document {
    /// Read getDocumentBuyerTaxRepresentativeAddress in document order.
    pub fn get_document_buyer_tax_representative_address(&self) -> DocumentBuyerTaxRepresentativeAddress<'_> {
        let x = Element(&self.root);
        DocumentBuyerTaxRepresentativeAddress{
line_one:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/PostalTradeAddress/LineOne"),
line_two:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/PostalTradeAddress/LineTwo"),
line_three:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/PostalTradeAddress/LineThree"),
post_code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/PostalTradeAddress/PostcodeCode"),
city:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/PostalTradeAddress/CityName"),
country:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/PostalTradeAddress/CountryID"),
sub_division:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/PostalTradeAddress/CountrySubDivisionName"),
}
    }
}

/// Fields of getDocumentBuyerTaxRepresentativeLegalOrganisation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerTaxRepresentativeLegalOrganisation<'a> {
    /// The legalOrgId field.
    pub legal_org_id: &'a str,
    /// The legalOrgType field.
    pub legal_org_type: &'a str,
    /// The legalOrgName field.
    pub legal_org_name: &'a str,
}
impl Document {
    /// Read getDocumentBuyerTaxRepresentativeLegalOrganisation in document order.
    pub fn get_document_buyer_tax_representative_legal_organisation(
        &self,
    ) -> DocumentBuyerTaxRepresentativeLegalOrganisation<'_> {
        let x = Element(&self.root);
        DocumentBuyerTaxRepresentativeLegalOrganisation{
legal_org_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/SpecifiedLegalOrganization/ID"),
legal_org_type:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/SpecifiedLegalOrganization/ID/@schemeID"),
legal_org_name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/SpecifiedLegalOrganization/TradingBusinessName"),
}
    }
}

/// Fields of getDocumentBuyerTaxRepresentativeContact. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerTaxRepresentativeContact<'a> {
    /// The contactPersonName field.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName field.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo field.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo field.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress field.
    pub contact_email_address: &'a str,
}
impl Document {
    /// Read getDocumentBuyerTaxRepresentativeContact in document order.
    pub fn get_document_buyer_tax_representative_contact(
        &self,
    ) -> Vec<DocumentBuyerTaxRepresentativeContact<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerTaxRepresentativeTradeParty/DefinedTradeContact").into_iter().map(|x|DocumentBuyerTaxRepresentativeContact{
contact_person_name:x.scalar("PersonName"),
contact_department_name:x.scalar("DepartmentName"),
contact_phone_no:x.scalar("TelephoneUniversalCommunication/CompleteNumber"),
contact_fax_no:x.scalar("FaxUniversalCommunication/CompleteNumber"),
contact_email_address:x.scalar("EmailURIUniversalCommunication/URIID"),
}).collect()
    }
}

/// Fields of getDocumentProductEndUser. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentProductEndUser<'a> {
    /// The name field.
    pub name: &'a str,
    /// The id field.
    pub id: Vec<&'a str>,
    /// The description field.
    pub description: &'a str,
}
impl Document {
    /// Read getDocumentProductEndUser in document order.
    pub fn get_document_product_end_user(&self) -> DocumentProductEndUser<'_> {
        let x = Element(&self.root);
        DocumentProductEndUser{
name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/Name"),
id:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/ID"),
description:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/Description"),
}
    }
}

/// Fields of getDocumentProductEndUserGlobalId. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentProductEndUserGlobalId<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentProductEndUserGlobalId in document order.
    pub fn get_document_product_end_user_global_id(&self) -> Vec<DocumentProductEndUserGlobalId<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/GlobalID").into_iter().map(|x|DocumentProductEndUserGlobalId{
scheme_id:x.scalar("@schemeID"),
identifier:x.scalar(""),
}).collect()
    }
}

/// Fields of getDocumentProductEndUserTaxRegistration. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentProductEndUserTaxRegistration<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentProductEndUserTaxRegistration in document order.
    pub fn get_document_product_end_user_tax_registration(
        &self,
    ) -> Vec<DocumentProductEndUserTaxRegistration<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/SpecifiedTaxRegistration").into_iter().map(|x|DocumentProductEndUserTaxRegistration{
scheme_id:x.scalar("ID/@schemeID"),
identifier:x.scalar("ID"),
}).collect()
    }
}

/// Fields of getDocumentProductEndUserAddress. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentProductEndUserAddress<'a> {
    /// The lineOne field.
    pub line_one: &'a str,
    /// The lineTwo field.
    pub line_two: &'a str,
    /// The lineThree field.
    pub line_three: &'a str,
    /// The postCode field.
    pub post_code: &'a str,
    /// The city field.
    pub city: &'a str,
    /// The country field.
    pub country: &'a str,
    /// The subDivision field.
    pub sub_division: Vec<&'a str>,
}
impl Document {
    /// Read getDocumentProductEndUserAddress in document order.
    pub fn get_document_product_end_user_address(&self) -> DocumentProductEndUserAddress<'_> {
        let x = Element(&self.root);
        DocumentProductEndUserAddress{
line_one:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/PostalTradeAddress/LineOne"),
line_two:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/PostalTradeAddress/LineTwo"),
line_three:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/PostalTradeAddress/LineThree"),
post_code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/PostalTradeAddress/PostcodeCode"),
city:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/PostalTradeAddress/CityName"),
country:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/PostalTradeAddress/CountryID"),
sub_division:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/PostalTradeAddress/CountrySubDivisionName"),
}
    }
}

/// Fields of getDocumentProductEndUserLegalOrganisation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentProductEndUserLegalOrganisation<'a> {
    /// The legalOrgId field.
    pub legal_org_id: &'a str,
    /// The legalOrgType field.
    pub legal_org_type: &'a str,
    /// The legalOrgName field.
    pub legal_org_name: &'a str,
}
impl Document {
    /// Read getDocumentProductEndUserLegalOrganisation in document order.
    pub fn get_document_product_end_user_legal_organisation(
        &self,
    ) -> DocumentProductEndUserLegalOrganisation<'_> {
        let x = Element(&self.root);
        DocumentProductEndUserLegalOrganisation{
legal_org_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/SpecifiedLegalOrganization/ID"),
legal_org_type:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/SpecifiedLegalOrganization/ID/@schemeID"),
legal_org_name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/SpecifiedLegalOrganization/TradingBusinessName"),
}
    }
}

/// Fields of getDocumentProductEndUserContact. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentProductEndUserContact<'a> {
    /// The contactPersonName field.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName field.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo field.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo field.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress field.
    pub contact_email_address: &'a str,
}
impl Document {
    /// Read getDocumentProductEndUserContact in document order.
    pub fn get_document_product_end_user_contact(&self) -> Vec<DocumentProductEndUserContact<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ProductEndUserTradeParty/DefinedTradeContact").into_iter().map(|x|DocumentProductEndUserContact{
contact_person_name:x.scalar("PersonName"),
contact_department_name:x.scalar("DepartmentName"),
contact_phone_no:x.scalar("TelephoneUniversalCommunication/CompleteNumber"),
contact_fax_no:x.scalar("FaxUniversalCommunication/CompleteNumber"),
contact_email_address:x.scalar("EmailURIUniversalCommunication/URIID"),
}).collect()
    }
}

/// Fields of getDocumentShipTo. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentShipTo<'a> {
    /// The name field.
    pub name: &'a str,
    /// The id field.
    pub id: Vec<&'a str>,
    /// The description field.
    pub description: &'a str,
}
impl Document {
    /// Read getDocumentShipTo in document order.
    pub fn get_document_ship_to(&self) -> DocumentShipTo<'_> {
        let x = Element(&self.root);
        DocumentShipTo {
            name: x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/Name"),
            id: x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/ID"),
            description: x.scalar(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/Description",
            ),
        }
    }
}

/// Fields of getDocumentShipToGlobalId. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentShipToGlobalId<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentShipToGlobalId in document order.
    pub fn get_document_ship_to_global_id(&self) -> Vec<DocumentShipToGlobalId<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/GlobalID")
            .into_iter()
            .map(|x| DocumentShipToGlobalId {
                scheme_id: x.scalar("@schemeID"),
                identifier: x.scalar(""),
            })
            .collect()
    }
}

/// Fields of getDocumentShipToTaxRegistration. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentShipToTaxRegistration<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentShipToTaxRegistration in document order.
    pub fn get_document_ship_to_tax_registration(&self) -> Vec<DocumentShipToTaxRegistration<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/SpecifiedTaxRegistration").into_iter().map(|x|DocumentShipToTaxRegistration{
scheme_id:x.scalar("ID/@schemeID"),
identifier:x.scalar("ID"),
}).collect()
    }
}

/// Fields of getDocumentShipToAddress. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentShipToAddress<'a> {
    /// The lineOne field.
    pub line_one: &'a str,
    /// The lineTwo field.
    pub line_two: &'a str,
    /// The lineThree field.
    pub line_three: &'a str,
    /// The postCode field.
    pub post_code: &'a str,
    /// The city field.
    pub city: &'a str,
    /// The country field.
    pub country: &'a str,
    /// The subDivision field.
    pub sub_division: Vec<&'a str>,
}
impl Document {
    /// Read getDocumentShipToAddress in document order.
    pub fn get_document_ship_to_address(&self) -> DocumentShipToAddress<'_> {
        let x = Element(&self.root);
        DocumentShipToAddress{
line_one:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/PostalTradeAddress/LineOne"),
line_two:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/PostalTradeAddress/LineTwo"),
line_three:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/PostalTradeAddress/LineThree"),
post_code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/PostalTradeAddress/PostcodeCode"),
city:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/PostalTradeAddress/CityName"),
country:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/PostalTradeAddress/CountryID"),
sub_division:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/PostalTradeAddress/CountrySubDivisionName"),
}
    }
}

/// Fields of getDocumentShipToLegalOrganisation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentShipToLegalOrganisation<'a> {
    /// The legalOrgid field.
    pub legal_orgid: &'a str,
    /// The legalOrgType field.
    pub legal_org_type: &'a str,
    /// The legalOrgName field.
    pub legal_org_name: &'a str,
}
impl Document {
    /// Read getDocumentShipToLegalOrganisation in document order.
    pub fn get_document_ship_to_legal_organisation(&self) -> DocumentShipToLegalOrganisation<'_> {
        let x = Element(&self.root);
        DocumentShipToLegalOrganisation{
legal_orgid:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/SpecifiedLegalOrganization/ID"),
legal_org_type:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/SpecifiedLegalOrganization/ID/@schemeID"),
legal_org_name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/SpecifiedLegalOrganization/TradingBusinessName"),
}
    }
}

/// Fields of getDocumentShipToContact. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentShipToContact<'a> {
    /// The contactPersonName field.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName field.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo field.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo field.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress field.
    pub contact_email_address: &'a str,
}
impl Document {
    /// Read getDocumentShipToContact in document order.
    pub fn get_document_ship_to_contact(&self) -> Vec<DocumentShipToContact<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipToTradeParty/DefinedTradeContact").into_iter().map(|x|DocumentShipToContact{
contact_person_name:x.scalar("PersonName"),
contact_department_name:x.scalar("DepartmentName"),
contact_phone_no:x.scalar("TelephoneUniversalCommunication/CompleteNumber"),
contact_fax_no:x.scalar("FaxUniversalCommunication/CompleteNumber"),
contact_email_address:x.scalar("EmailURIUniversalCommunication/URIID"),
}).collect()
    }
}

/// Fields of getDocumentUltimateShipTo. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentUltimateShipTo<'a> {
    /// The name field.
    pub name: &'a str,
    /// The id field.
    pub id: Vec<&'a str>,
    /// The description field.
    pub description: &'a str,
}
impl Document {
    /// Read getDocumentUltimateShipTo in document order.
    pub fn get_document_ultimate_ship_to(&self) -> DocumentUltimateShipTo<'_> {
        let x = Element(&self.root);
        DocumentUltimateShipTo{
name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/Name"),
id:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/ID"),
description:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/Description"),
}
    }
}

/// Fields of getDocumentUltimateShipToGlobalId. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentUltimateShipToGlobalId<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentUltimateShipToGlobalId in document order.
    pub fn get_document_ultimate_ship_to_global_id(&self) -> Vec<DocumentUltimateShipToGlobalId<'_>> {
        Element(&self.root)
            .all(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/GlobalID",
            )
            .into_iter()
            .map(|x| DocumentUltimateShipToGlobalId {
                scheme_id: x.scalar("@schemeID"),
                identifier: x.scalar(""),
            })
            .collect()
    }
}

/// Fields of getDocumentUltimateShipToTaxRegistration. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentUltimateShipToTaxRegistration<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentUltimateShipToTaxRegistration in document order.
    pub fn get_document_ultimate_ship_to_tax_registration(
        &self,
    ) -> Vec<DocumentUltimateShipToTaxRegistration<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/SpecifiedTaxRegistration").into_iter().map(|x|DocumentUltimateShipToTaxRegistration{
scheme_id:x.scalar("ID/@schemeID"),
identifier:x.scalar("ID"),
}).collect()
    }
}

/// Fields of getDocumentUltimateShipToAddress. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentUltimateShipToAddress<'a> {
    /// The lineOne field.
    pub line_one: &'a str,
    /// The lineTwo field.
    pub line_two: &'a str,
    /// The lineThree field.
    pub line_three: &'a str,
    /// The postCode field.
    pub post_code: &'a str,
    /// The city field.
    pub city: &'a str,
    /// The country field.
    pub country: &'a str,
    /// The subDivision field.
    pub sub_division: Vec<&'a str>,
}
impl Document {
    /// Read getDocumentUltimateShipToAddress in document order.
    pub fn get_document_ultimate_ship_to_address(&self) -> DocumentUltimateShipToAddress<'_> {
        let x = Element(&self.root);
        DocumentUltimateShipToAddress{
line_one:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/PostalTradeAddress/LineOne"),
line_two:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/PostalTradeAddress/LineTwo"),
line_three:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/PostalTradeAddress/LineThree"),
post_code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/PostalTradeAddress/PostcodeCode"),
city:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/PostalTradeAddress/CityName"),
country:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/PostalTradeAddress/CountryID"),
sub_division:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/PostalTradeAddress/CountrySubDivisionName"),
}
    }
}

/// Fields of getDocumentUltimateShipToLegalOrganisation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentUltimateShipToLegalOrganisation<'a> {
    /// The legalOrgId field.
    pub legal_org_id: &'a str,
    /// The legalOrgType field.
    pub legal_org_type: &'a str,
    /// The legalOrgName field.
    pub legal_org_name: &'a str,
}
impl Document {
    /// Read getDocumentUltimateShipToLegalOrganisation in document order.
    pub fn get_document_ultimate_ship_to_legal_organisation(
        &self,
    ) -> DocumentUltimateShipToLegalOrganisation<'_> {
        let x = Element(&self.root);
        DocumentUltimateShipToLegalOrganisation{
legal_org_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/SpecifiedLegalOrganization/ID"),
legal_org_type:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/SpecifiedLegalOrganization/ID/@schemeID"),
legal_org_name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/SpecifiedLegalOrganization/TradingBusinessName"),
}
    }
}

/// Fields of getDocumentUltimateShipToContact. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentUltimateShipToContact<'a> {
    /// The contactPersonName field.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName field.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo field.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo field.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress field.
    pub contact_email_address: &'a str,
}
impl Document {
    /// Read getDocumentUltimateShipToContact in document order.
    pub fn get_document_ultimate_ship_to_contact(&self) -> Vec<DocumentUltimateShipToContact<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/UltimateShipToTradeParty/DefinedTradeContact").into_iter().map(|x|DocumentUltimateShipToContact{
contact_person_name:x.scalar("PersonName"),
contact_department_name:x.scalar("DepartmentName"),
contact_phone_no:x.scalar("TelephoneUniversalCommunication/CompleteNumber"),
contact_fax_no:x.scalar("FaxUniversalCommunication/CompleteNumber"),
contact_email_address:x.scalar("EmailURIUniversalCommunication/URIID"),
}).collect()
    }
}

/// Fields of getDocumentShipFrom. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentShipFrom<'a> {
    /// The name field.
    pub name: &'a str,
    /// The id field.
    pub id: Vec<&'a str>,
    /// The description field.
    pub description: &'a str,
}
impl Document {
    /// Read getDocumentShipFrom in document order.
    pub fn get_document_ship_from(&self) -> DocumentShipFrom<'_> {
        let x = Element(&self.root);
        DocumentShipFrom {
            name: x
                .scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/Name"),
            id: x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/ID"),
            description: x.scalar(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/Description",
            ),
        }
    }
}

/// Fields of getDocumentShipFromGlobalId. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentShipFromGlobalId<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentShipFromGlobalId in document order.
    pub fn get_document_ship_from_global_id(&self) -> Vec<DocumentShipFromGlobalId<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/GlobalID")
            .into_iter()
            .map(|x| DocumentShipFromGlobalId {
                scheme_id: x.scalar("@schemeID"),
                identifier: x.scalar(""),
            })
            .collect()
    }
}

/// Fields of getDocumentShipFromTaxRegistration. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentShipFromTaxRegistration<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentShipFromTaxRegistration in document order.
    pub fn get_document_ship_from_tax_registration(&self) -> Vec<DocumentShipFromTaxRegistration<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/SpecifiedTaxRegistration").into_iter().map(|x|DocumentShipFromTaxRegistration{
scheme_id:x.scalar("ID/@schemeID"),
identifier:x.scalar("ID"),
}).collect()
    }
}

/// Fields of getDocumentShipFromAddress. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentShipFromAddress<'a> {
    /// The lineOne field.
    pub line_one: &'a str,
    /// The lineTwo field.
    pub line_two: &'a str,
    /// The lineThree field.
    pub line_three: &'a str,
    /// The postCode field.
    pub post_code: &'a str,
    /// The city field.
    pub city: &'a str,
    /// The country field.
    pub country: &'a str,
    /// The subDivision field.
    pub sub_division: Vec<&'a str>,
}
impl Document {
    /// Read getDocumentShipFromAddress in document order.
    pub fn get_document_ship_from_address(&self) -> DocumentShipFromAddress<'_> {
        let x = Element(&self.root);
        DocumentShipFromAddress{
line_one:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/PostalTradeAddress/LineOne"),
line_two:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/PostalTradeAddress/LineTwo"),
line_three:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/PostalTradeAddress/LineThree"),
post_code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/PostalTradeAddress/PostcodeCode"),
city:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/PostalTradeAddress/CityName"),
country:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/PostalTradeAddress/CountryID"),
sub_division:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/PostalTradeAddress/CountrySubDivisionName"),
}
    }
}

/// Fields of getDocumentShipFromLegalOrganisation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentShipFromLegalOrganisation<'a> {
    /// The legalOrgId field.
    pub legal_org_id: &'a str,
    /// The legalOrgType field.
    pub legal_org_type: &'a str,
    /// The legalOrgName field.
    pub legal_org_name: &'a str,
}
impl Document {
    /// Read getDocumentShipFromLegalOrganisation in document order.
    pub fn get_document_ship_from_legal_organisation(&self) -> DocumentShipFromLegalOrganisation<'_> {
        let x = Element(&self.root);
        DocumentShipFromLegalOrganisation{
legal_org_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/SpecifiedLegalOrganization/ID"),
legal_org_type:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/SpecifiedLegalOrganization/ID/@schemeID"),
legal_org_name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/SpecifiedLegalOrganization/TradingBusinessName"),
}
    }
}

/// Fields of getDocumentShipFromContact. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentShipFromContact<'a> {
    /// The contactPersonName field.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName field.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo field.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo field.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress field.
    pub contact_email_address: &'a str,
}
impl Document {
    /// Read getDocumentShipFromContact in document order.
    pub fn get_document_ship_from_contact(&self) -> Vec<DocumentShipFromContact<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ShipFromTradeParty/DefinedTradeContact").into_iter().map(|x|DocumentShipFromContact{
contact_person_name:x.scalar("PersonName"),
contact_department_name:x.scalar("DepartmentName"),
contact_phone_no:x.scalar("TelephoneUniversalCommunication/CompleteNumber"),
contact_fax_no:x.scalar("FaxUniversalCommunication/CompleteNumber"),
contact_email_address:x.scalar("EmailURIUniversalCommunication/URIID"),
}).collect()
    }
}

/// Fields of getDocumentInvoicer. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoicer<'a> {
    /// The name field.
    pub name: &'a str,
    /// The id field.
    pub id: Vec<&'a str>,
    /// The description field.
    pub description: &'a str,
}
impl Document {
    /// Read getDocumentInvoicer in document order.
    pub fn get_document_invoicer(&self) -> DocumentInvoicer<'_> {
        let x = Element(&self.root);
        DocumentInvoicer {
            name: x.scalar(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/Name",
            ),
            id: x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/ID"),
            description: x.scalar(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/Description",
            ),
        }
    }
}

/// Fields of getDocumentInvoicerGlobalId. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoicerGlobalId<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentInvoicerGlobalId in document order.
    pub fn get_document_invoicer_global_id(&self) -> Vec<DocumentInvoicerGlobalId<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/GlobalID")
            .into_iter()
            .map(|x| DocumentInvoicerGlobalId {
                scheme_id: x.scalar("@schemeID"),
                identifier: x.scalar(""),
            })
            .collect()
    }
}

/// Fields of getDocumentInvoicerTaxRegistration. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoicerTaxRegistration<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentInvoicerTaxRegistration in document order.
    pub fn get_document_invoicer_tax_registration(&self) -> Vec<DocumentInvoicerTaxRegistration<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/SpecifiedTaxRegistration").into_iter().map(|x|DocumentInvoicerTaxRegistration{
scheme_id:x.scalar("ID/@schemeID"),
identifier:x.scalar("ID"),
}).collect()
    }
}

/// Fields of getDocumentInvoicerAddress. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoicerAddress<'a> {
    /// The lineOne field.
    pub line_one: &'a str,
    /// The lineTwo field.
    pub line_two: &'a str,
    /// The lineThree field.
    pub line_three: &'a str,
    /// The postCode field.
    pub post_code: &'a str,
    /// The city field.
    pub city: &'a str,
    /// The country field.
    pub country: &'a str,
    /// The subDivision field.
    pub sub_division: Vec<&'a str>,
}
impl Document {
    /// Read getDocumentInvoicerAddress in document order.
    pub fn get_document_invoicer_address(&self) -> DocumentInvoicerAddress<'_> {
        let x = Element(&self.root);
        DocumentInvoicerAddress{
line_one:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/PostalTradeAddress/LineOne"),
line_two:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/PostalTradeAddress/LineTwo"),
line_three:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/PostalTradeAddress/LineThree"),
post_code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/PostalTradeAddress/PostcodeCode"),
city:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/PostalTradeAddress/CityName"),
country:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/PostalTradeAddress/CountryID"),
sub_division:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/PostalTradeAddress/CountrySubDivisionName"),
}
    }
}

/// Fields of getDocumentInvoicerLegalOrganisation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoicerLegalOrganisation<'a> {
    /// The legalOrgId field.
    pub legal_org_id: &'a str,
    /// The legalOrgType field.
    pub legal_org_type: &'a str,
    /// The legalOrgName field.
    pub legal_org_name: &'a str,
}
impl Document {
    /// Read getDocumentInvoicerLegalOrganisation in document order.
    pub fn get_document_invoicer_legal_organisation(&self) -> DocumentInvoicerLegalOrganisation<'_> {
        let x = Element(&self.root);
        DocumentInvoicerLegalOrganisation{
legal_org_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/SpecifiedLegalOrganization/ID"),
legal_org_type:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/SpecifiedLegalOrganization/ID/@schemeID"),
legal_org_name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/SpecifiedLegalOrganization/TradingBusinessName"),
}
    }
}

/// Fields of getDocumentInvoicerContact. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoicerContact<'a> {
    /// The contactPersonName field.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName field.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo field.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo field.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress field.
    pub contact_email_address: &'a str,
}
impl Document {
    /// Read getDocumentInvoicerContact in document order.
    pub fn get_document_invoicer_contact(&self) -> Vec<DocumentInvoicerContact<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoicerTradeParty/DefinedTradeContact").into_iter().map(|x|DocumentInvoicerContact{
contact_person_name:x.scalar("PersonName"),
contact_department_name:x.scalar("DepartmentName"),
contact_phone_no:x.scalar("TelephoneUniversalCommunication/CompleteNumber"),
contact_fax_no:x.scalar("FaxUniversalCommunication/CompleteNumber"),
contact_email_address:x.scalar("EmailURIUniversalCommunication/URIID"),
}).collect()
    }
}

/// Fields of getDocumentInvoicee. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoicee<'a> {
    /// The name field.
    pub name: &'a str,
    /// The id field.
    pub id: Vec<&'a str>,
    /// The description field.
    pub description: &'a str,
}
impl Document {
    /// Read getDocumentInvoicee in document order.
    pub fn get_document_invoicee(&self) -> DocumentInvoicee<'_> {
        let x = Element(&self.root);
        DocumentInvoicee {
            name: x.scalar(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/Name",
            ),
            id: x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/ID"),
            description: x.scalar(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/Description",
            ),
        }
    }
}

/// Fields of getDocumentInvoiceeGlobalId. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoiceeGlobalId<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentInvoiceeGlobalId in document order.
    pub fn get_document_invoicee_global_id(&self) -> Vec<DocumentInvoiceeGlobalId<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/GlobalID")
            .into_iter()
            .map(|x| DocumentInvoiceeGlobalId {
                scheme_id: x.scalar("@schemeID"),
                identifier: x.scalar(""),
            })
            .collect()
    }
}

/// Fields of getDocumentInvoiceeTaxRegistration. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoiceeTaxRegistration<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentInvoiceeTaxRegistration in document order.
    pub fn get_document_invoicee_tax_registration(&self) -> Vec<DocumentInvoiceeTaxRegistration<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/SpecifiedTaxRegistration").into_iter().map(|x|DocumentInvoiceeTaxRegistration{
scheme_id:x.scalar("ID/@schemeID"),
identifier:x.scalar("ID"),
}).collect()
    }
}

/// Fields of getDocumentInvoiceeAddress. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoiceeAddress<'a> {
    /// The lineOne field.
    pub line_one: &'a str,
    /// The lineTwo field.
    pub line_two: &'a str,
    /// The lineThree field.
    pub line_three: &'a str,
    /// The postCode field.
    pub post_code: &'a str,
    /// The city field.
    pub city: &'a str,
    /// The country field.
    pub country: &'a str,
    /// The subDivision field.
    pub sub_division: Vec<&'a str>,
}
impl Document {
    /// Read getDocumentInvoiceeAddress in document order.
    pub fn get_document_invoicee_address(&self) -> DocumentInvoiceeAddress<'_> {
        let x = Element(&self.root);
        DocumentInvoiceeAddress{
line_one:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/PostalTradeAddress/LineOne"),
line_two:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/PostalTradeAddress/LineTwo"),
line_three:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/PostalTradeAddress/LineThree"),
post_code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/PostalTradeAddress/PostcodeCode"),
city:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/PostalTradeAddress/CityName"),
country:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/PostalTradeAddress/CountryID"),
sub_division:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/PostalTradeAddress/CountrySubDivisionName"),
}
    }
}

/// Fields of getDocumentInvoiceeLegalOrganisation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoiceeLegalOrganisation<'a> {
    /// The legalOrgId field.
    pub legal_org_id: &'a str,
    /// The legalOrgType field.
    pub legal_org_type: &'a str,
    /// The legalOrgName field.
    pub legal_org_name: &'a str,
}
impl Document {
    /// Read getDocumentInvoiceeLegalOrganisation in document order.
    pub fn get_document_invoicee_legal_organisation(&self) -> DocumentInvoiceeLegalOrganisation<'_> {
        let x = Element(&self.root);
        DocumentInvoiceeLegalOrganisation{
legal_org_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/SpecifiedLegalOrganization/ID"),
legal_org_type:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/SpecifiedLegalOrganization/ID/@schemeID"),
legal_org_name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/SpecifiedLegalOrganization/TradingBusinessName"),
}
    }
}

/// Fields of getDocumentInvoiceeContact. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoiceeContact<'a> {
    /// The contactPersonName field.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName field.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo field.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo field.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress field.
    pub contact_email_address: &'a str,
}
impl Document {
    /// Read getDocumentInvoiceeContact in document order.
    pub fn get_document_invoicee_contact(&self) -> Vec<DocumentInvoiceeContact<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceeTradeParty/DefinedTradeContact").into_iter().map(|x|DocumentInvoiceeContact{
contact_person_name:x.scalar("PersonName"),
contact_department_name:x.scalar("DepartmentName"),
contact_phone_no:x.scalar("TelephoneUniversalCommunication/CompleteNumber"),
contact_fax_no:x.scalar("FaxUniversalCommunication/CompleteNumber"),
contact_email_address:x.scalar("EmailURIUniversalCommunication/URIID"),
}).collect()
    }
}

/// Fields of getDocumentPayee. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPayee<'a> {
    /// The name field.
    pub name: &'a str,
    /// The id field.
    pub id: Vec<&'a str>,
    /// The description field.
    pub description: &'a str,
}
impl Document {
    /// Read getDocumentPayee in document order.
    pub fn get_document_payee(&self) -> DocumentPayee<'_> {
        let x = Element(&self.root);
        DocumentPayee {
            name: x
                .scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/Name"),
            id: x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/ID"),
            description: x.scalar(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/Description",
            ),
        }
    }
}

/// Fields of getDocumentPayeeGlobalId. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPayeeGlobalId<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentPayeeGlobalId in document order.
    pub fn get_document_payee_global_id(&self) -> Vec<DocumentPayeeGlobalId<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/GlobalID")
            .into_iter()
            .map(|x| DocumentPayeeGlobalId {
                scheme_id: x.scalar("@schemeID"),
                identifier: x.scalar(""),
            })
            .collect()
    }
}

/// Fields of getDocumentPayeeTaxRegistration. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPayeeTaxRegistration<'a> {
    /// The schemeID field.
    pub scheme_id: &'a str,
    /// The identifier field.
    pub identifier: &'a str,
}
impl Document {
    /// Read getDocumentPayeeTaxRegistration in document order.
    pub fn get_document_payee_tax_registration(&self) -> Vec<DocumentPayeeTaxRegistration<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/SpecifiedTaxRegistration").into_iter().map(|x|DocumentPayeeTaxRegistration{
scheme_id:x.scalar("ID/@schemeID"),
identifier:x.scalar("ID"),
}).collect()
    }
}

/// Fields of getDocumentPayeeAddress. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPayeeAddress<'a> {
    /// The lineOne field.
    pub line_one: &'a str,
    /// The lineTwo field.
    pub line_two: &'a str,
    /// The lineThree field.
    pub line_three: &'a str,
    /// The postCode field.
    pub post_code: &'a str,
    /// The city field.
    pub city: &'a str,
    /// The country field.
    pub country: &'a str,
    /// The subDivision field.
    pub sub_division: Vec<&'a str>,
}
impl Document {
    /// Read getDocumentPayeeAddress in document order.
    pub fn get_document_payee_address(&self) -> DocumentPayeeAddress<'_> {
        let x = Element(&self.root);
        DocumentPayeeAddress{
line_one:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/PostalTradeAddress/LineOne"),
line_two:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/PostalTradeAddress/LineTwo"),
line_three:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/PostalTradeAddress/LineThree"),
post_code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/PostalTradeAddress/PostcodeCode"),
city:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/PostalTradeAddress/CityName"),
country:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/PostalTradeAddress/CountryID"),
sub_division:x.texts("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/PostalTradeAddress/CountrySubDivisionName"),
}
    }
}

/// Fields of getDocumentPayeeLegalOrganisation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPayeeLegalOrganisation<'a> {
    /// The legalOrgId field.
    pub legal_org_id: &'a str,
    /// The legalOrgType field.
    pub legal_org_type: &'a str,
    /// The legalOrgName field.
    pub legal_org_name: &'a str,
}
impl Document {
    /// Read getDocumentPayeeLegalOrganisation in document order.
    pub fn get_document_payee_legal_organisation(&self) -> DocumentPayeeLegalOrganisation<'_> {
        let x = Element(&self.root);
        DocumentPayeeLegalOrganisation{
legal_org_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/SpecifiedLegalOrganization/ID"),
legal_org_type:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/SpecifiedLegalOrganization/ID/@schemeID"),
legal_org_name:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/SpecifiedLegalOrganization/TradingBusinessName"),
}
    }
}

/// Fields of getDocumentPayeeContact. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPayeeContact<'a> {
    /// The contactPersonName field.
    pub contact_person_name: &'a str,
    /// The contactDepartmentName field.
    pub contact_department_name: &'a str,
    /// The contactPhoneNo field.
    pub contact_phone_no: &'a str,
    /// The contactFaxNo field.
    pub contact_fax_no: &'a str,
    /// The contactEmailAddress field.
    pub contact_email_address: &'a str,
}
impl Document {
    /// Read getDocumentPayeeContact in document order.
    pub fn get_document_payee_contact(&self) -> Vec<DocumentPayeeContact<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/PayeeTradeParty/DefinedTradeContact").into_iter().map(|x|DocumentPayeeContact{
contact_person_name:x.scalar("PersonName"),
contact_department_name:x.scalar("DepartmentName"),
contact_phone_no:x.scalar("TelephoneUniversalCommunication/CompleteNumber"),
contact_fax_no:x.scalar("FaxUniversalCommunication/CompleteNumber"),
contact_email_address:x.scalar("EmailURIUniversalCommunication/URIID"),
}).collect()
    }
}

/// Fields of getDocumentDeliveryTerms. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentDeliveryTerms<'a> {
    /// The code field.
    pub code: &'a str,
}
impl Document {
    /// Read getDocumentDeliveryTerms in document order.
    pub fn get_document_delivery_terms(&self) -> DocumentDeliveryTerms<'_> {
        let x = Element(&self.root);
        DocumentDeliveryTerms{
code:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ApplicableTradeDeliveryTerms/DeliveryTypeCode"),
}
    }
}

/// Fields of getDocumentSellerOrderReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSellerOrderReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl Document {
    /// Read getDocumentSellerOrderReferencedDocument in document order.
    pub fn get_document_seller_order_referenced_document(&self) -> DocumentSellerOrderReferencedDocument<'_> {
        let x = Element(&self.root);
        DocumentSellerOrderReferencedDocument{
issuer_assigned_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerOrderReferencedDocument/IssuerAssignedID"),
issue_date:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SellerOrderReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentBuyerOrderReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBuyerOrderReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl Document {
    /// Read getDocumentBuyerOrderReferencedDocument in document order.
    pub fn get_document_buyer_order_referenced_document(&self) -> DocumentBuyerOrderReferencedDocument<'_> {
        let x = Element(&self.root);
        DocumentBuyerOrderReferencedDocument{
issuer_assigned_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerOrderReferencedDocument/IssuerAssignedID"),
issue_date:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/BuyerOrderReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentQuotationReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentQuotationReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl Document {
    /// Read getDocumentQuotationReferencedDocument in document order.
    pub fn get_document_quotation_referenced_document(&self) -> DocumentQuotationReferencedDocument<'_> {
        let x = Element(&self.root);
        DocumentQuotationReferencedDocument{
issuer_assigned_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/QuotationReferencedDocument/IssuerAssignedID"),
issue_date:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/QuotationReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentContractReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentContractReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl Document {
    /// Read getDocumentContractReferencedDocument in document order.
    pub fn get_document_contract_referenced_document(&self) -> DocumentContractReferencedDocument<'_> {
        let x = Element(&self.root);
        DocumentContractReferencedDocument{
issuer_assigned_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ContractReferencedDocument/IssuerAssignedID"),
issue_date:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/ContractReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentAdditionalReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentAdditionalReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The typeCode field.
    pub type_code: &'a str,
    /// The uriId field.
    pub uri_id: &'a str,
    /// The name field.
    pub name: Vec<&'a str>,
    /// The refTypeCode field.
    pub ref_type_code: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
    /// The binaryMimeCode field.
    pub binary_mime_code: &'a str,
    /// The binaryFilename field.
    pub binary_filename: &'a str,
    /// The base64Data field.
    pub base64_data: &'a str,
}
impl Document {
    /// Read getDocumentAdditionalReferencedDocument in document order.
    pub fn get_document_additional_referenced_document(
        &self,
    ) -> Vec<DocumentAdditionalReferencedDocument<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/AdditionalReferencedDocument")
            .into_iter()
            .map(|x| DocumentAdditionalReferencedDocument {
                issuer_assigned_id: x.scalar("IssuerAssignedID"),
                type_code: x.scalar("TypeCode"),
                uri_id: x.scalar("URIID"),
                name: x.texts("Name"),
                ref_type_code: x.scalar("ReferenceTypeCode"),
                issue_date: x.scalar("FormattedIssueDateTime/DateTimeString"),
                binary_mime_code: x.scalar("AttachmentBinaryObject/@mimeCode"),
                binary_filename: x.scalar("AttachmentBinaryObject/@filename"),
                base64_data: x.scalar("AttachmentBinaryObject"),
            })
            .collect()
    }
}

/// Fields of getDocumentAdditionalReferencedDocuments. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentAdditionalReferencedDocuments<'a> {
    /// The IssuerAssignedID field.
    pub issuer_assigned_id: &'a str,
    /// The URIID field.
    pub uriid: &'a str,
    /// The LineID field.
    pub line_id: &'a str,
    /// The TypeCode field.
    pub type_code: &'a str,
    /// The ReferenceTypeCode field.
    pub reference_type_code: &'a str,
    /// The FormattedIssueDateTime field.
    pub formatted_issue_date_time: &'a str,
}
impl Document {
    /// Read getDocumentAdditionalReferencedDocuments in document order.
    pub fn get_document_additional_referenced_documents(
        &self,
    ) -> Vec<DocumentAdditionalReferencedDocuments<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/AdditionalReferencedDocument")
            .into_iter()
            .map(|x| DocumentAdditionalReferencedDocuments {
                issuer_assigned_id: x.scalar("IssuerAssignedID"),
                uriid: x.scalar("URIID"),
                line_id: x.scalar("LineID"),
                type_code: x.scalar("TypeCode"),
                reference_type_code: x.scalar("ReferenceTypeCode"),
                formatted_issue_date_time: x.scalar("FormattedIssueDateTime/DateTimeString"),
            })
            .collect()
    }
}

/// Fields of getDocumentInvoiceReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoiceReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The typeCode field.
    pub type_code: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl Document {
    /// Read getDocumentInvoiceReferencedDocument in document order.
    pub fn get_document_invoice_referenced_document(&self) -> Vec<DocumentInvoiceReferencedDocument<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceReferencedDocument")
            .into_iter()
            .map(|x| DocumentInvoiceReferencedDocument {
                issuer_assigned_id: x.scalar("IssuerAssignedID"),
                type_code: x.scalar("TypeCode"),
                issue_date: x.scalar("FormattedIssueDateTime/DateTimeString"),
            })
            .collect()
    }
}

/// Fields of getDocumentInvoiceReferencedDocuments. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInvoiceReferencedDocuments<'a> {
    /// The IssuerAssignedID field.
    pub issuer_assigned_id: &'a str,
    /// The TypeCode field.
    pub type_code: &'a str,
    /// The FormattedIssueDateTime field.
    pub formatted_issue_date_time: &'a str,
}
impl Document {
    /// Read getDocumentInvoiceReferencedDocuments in document order.
    pub fn get_document_invoice_referenced_documents(&self) -> Vec<DocumentInvoiceReferencedDocuments<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/InvoiceReferencedDocument")
            .into_iter()
            .map(|x| DocumentInvoiceReferencedDocuments {
                issuer_assigned_id: x.scalar("IssuerAssignedID"),
                type_code: x.scalar("TypeCode"),
                formatted_issue_date_time: x.scalar("FormattedIssueDateTime/DateTimeString"),
            })
            .collect()
    }
}

/// Fields of getDocumentProcuringProject. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentProcuringProject<'a> {
    /// The id field.
    pub id: &'a str,
    /// The name field.
    pub name: &'a str,
}
impl Document {
    /// Read getDocumentProcuringProject in document order.
    pub fn get_document_procuring_project(&self) -> DocumentProcuringProject<'_> {
        let x = Element(&self.root);
        DocumentProcuringProject {
            id: x.scalar(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SpecifiedProcuringProject/ID",
            ),
            name: x.scalar(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/SpecifiedProcuringProject/Name",
            ),
        }
    }
}

/// Fields of getDocumentUltimateCustomerOrderReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentUltimateCustomerOrderReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl Document {
    /// Read getDocumentUltimateCustomerOrderReferencedDocument in document order.
    pub fn get_document_ultimate_customer_order_referenced_document(
        &self,
    ) -> Vec<DocumentUltimateCustomerOrderReferencedDocument<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/UltimateCustomerOrderReferencedDocument").into_iter().map(|x|DocumentUltimateCustomerOrderReferencedDocument{
issuer_assigned_id:x.scalar("IssuerAssignedID"),
issue_date:x.scalar("FormattedIssueDateTime/DateTimeString"),
}).collect()
    }
}

/// Fields of getDocumentUltimateCustomerOrderReferencedDocuments. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentUltimateCustomerOrderReferencedDocuments<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl Document {
    /// Read getDocumentUltimateCustomerOrderReferencedDocuments in document order.
    pub fn get_document_ultimate_customer_order_referenced_documents(
        &self,
    ) -> Vec<DocumentUltimateCustomerOrderReferencedDocuments<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeAgreement/UltimateCustomerOrderReferencedDocument").into_iter().map(|x|DocumentUltimateCustomerOrderReferencedDocuments{
issuer_assigned_id:x.scalar("IssuerAssignedID"),
issue_date:x.scalar("FormattedIssueDateTime/DateTimeString"),
}).collect()
    }
}

/// Fields of getDocumentSupplyChainEvent. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSupplyChainEvent<'a> {
    /// The date field.
    pub date: &'a str,
}
impl Document {
    /// Read getDocumentSupplyChainEvent in document order.
    pub fn get_document_supply_chain_event(&self) -> DocumentSupplyChainEvent<'_> {
        let x = Element(&self.root);
        DocumentSupplyChainEvent{
date:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ActualDeliverySupplyChainEvent/OccurrenceDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentDespatchAdviceReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentDespatchAdviceReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl Document {
    /// Read getDocumentDespatchAdviceReferencedDocument in document order.
    pub fn get_document_despatch_advice_referenced_document(
        &self,
    ) -> DocumentDespatchAdviceReferencedDocument<'_> {
        let x = Element(&self.root);
        DocumentDespatchAdviceReferencedDocument{
issuer_assigned_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/DespatchAdviceReferencedDocument/IssuerAssignedID"),
issue_date:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/DespatchAdviceReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentReceivingAdviceReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentReceivingAdviceReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl Document {
    /// Read getDocumentReceivingAdviceReferencedDocument in document order.
    pub fn get_document_receiving_advice_referenced_document(
        &self,
    ) -> DocumentReceivingAdviceReferencedDocument<'_> {
        let x = Element(&self.root);
        DocumentReceivingAdviceReferencedDocument{
issuer_assigned_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ReceivingAdviceReferencedDocument/IssuerAssignedID"),
issue_date:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/ReceivingAdviceReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentDeliveryNoteReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentDeliveryNoteReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl Document {
    /// Read getDocumentDeliveryNoteReferencedDocument in document order.
    pub fn get_document_delivery_note_referenced_document(
        &self,
    ) -> DocumentDeliveryNoteReferencedDocument<'_> {
        let x = Element(&self.root);
        DocumentDeliveryNoteReferencedDocument{
issuer_assigned_id:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/DeliveryNoteReferencedDocument/IssuerAssignedID"),
issue_date:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeDelivery/DeliveryNoteReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentPaymentMeans. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPaymentMeans<'a> {
    /// The typeCode field.
    pub type_code: &'a str,
    /// The information field.
    pub information: &'a str,
    /// The cardType field.
    pub card_type: &'a str,
    /// The cardId field.
    pub card_id: &'a str,
    /// The cardHolderName field.
    pub card_holder_name: &'a str,
    /// The buyerIban field.
    pub buyer_iban: &'a str,
    /// The payeeIban field.
    pub payee_iban: &'a str,
    /// The payeeAccountName field.
    pub payee_account_name: &'a str,
    /// The payeePropId field.
    pub payee_prop_id: &'a str,
    /// The payeeBic field.
    pub payee_bic: &'a str,
}
impl Document {
    /// Read getDocumentPaymentMeans in document order.
    pub fn get_document_payment_means(&self) -> Vec<DocumentPaymentMeans<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradeSettlementPaymentMeans").into_iter().map(|x|DocumentPaymentMeans{
type_code:x.scalar("TypeCode"),
information:x.scalar("Information"),
card_type:x.scalar("ApplicableTradeSettlementFinancialCard/ID/@schemeID"),
card_id:x.scalar("ApplicableTradeSettlementFinancialCard/ID"),
card_holder_name:x.scalar("ApplicableTradeSettlementFinancialCard/CardholderName"),
buyer_iban:x.scalar("PayerPartyDebtorFinancialAccount/IBANID"),
payee_iban:x.scalar("PayeePartyCreditorFinancialAccount/IBANID"),
payee_account_name:x.scalar("PayeePartyCreditorFinancialAccount/AccountName"),
payee_prop_id:x.scalar("PayeePartyCreditorFinancialAccount/ProprietaryID"),
payee_bic:x.scalar("PayeeSpecifiedCreditorFinancialInstitution/BICID"),
}).collect()
    }
}

/// Fields of getDocumentTax. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentTax<'a> {
    /// The categoryCode field.
    pub category_code: &'a str,
    /// The typeCode field.
    pub type_code: &'a str,
    /// The basisAmount field.
    pub basis_amount: &'a str,
    /// The calculatedAmount field.
    pub calculated_amount: &'a str,
    /// The rateApplicablePercent field.
    pub rate_applicable_percent: &'a str,
    /// The exemptionReason field.
    pub exemption_reason: &'a str,
    /// The exemptionReasonCode field.
    pub exemption_reason_code: &'a str,
    /// The lineTotalBasisAmount field.
    pub line_total_basis_amount: &'a str,
    /// The allowanceChargeBasisAmount field.
    pub allowance_charge_basis_amount: &'a str,
    /// The taxPointDate field.
    pub tax_point_date: &'a str,
    /// The dueDateTypeCode field.
    pub due_date_type_code: &'a str,
}
impl Document {
    /// Read getDocumentTax in document order.
    pub fn get_document_tax(&self) -> Vec<DocumentTax<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/ApplicableTradeTax")
            .into_iter()
            .map(|x| DocumentTax {
                category_code: x.scalar("CategoryCode"),
                type_code: x.scalar("TypeCode"),
                basis_amount: x.scalar("BasisAmount"),
                calculated_amount: x.scalar("CalculatedAmount"),
                rate_applicable_percent: x.scalar("RateApplicablePercent"),
                exemption_reason: x.scalar("ExemptionReason"),
                exemption_reason_code: x.scalar("ExemptionReasonCode"),
                line_total_basis_amount: x.scalar("LineTotalBasisAmount"),
                allowance_charge_basis_amount: x.scalar("AllowanceChargeBasisAmount"),
                tax_point_date: x.scalar("TaxPointDate/DateString"),
                due_date_type_code: x.scalar("DueDateTypeCode"),
            })
            .collect()
    }
}

/// Fields of getDocumentBillingPeriod. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentBillingPeriod<'a> {
    /// The startDate field.
    pub start_date: &'a str,
    /// The endDate field.
    pub end_date: &'a str,
}
impl Document {
    /// Read getDocumentBillingPeriod in document order.
    pub fn get_document_billing_period(&self) -> DocumentBillingPeriod<'_> {
        let x = Element(&self.root);
        DocumentBillingPeriod{
start_date:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/BillingSpecifiedPeriod/StartDateTime/DateTimeString"),
end_date:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/BillingSpecifiedPeriod/EndDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentAllowanceCharges. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentAllowanceCharges<'a> {
    /// The chargeindicator field.
    pub chargeindicator: &'a str,
    /// The sequencenumeric field.
    pub sequencenumeric: &'a str,
    /// The calculationpercent field.
    pub calculationpercent: &'a str,
    /// The basisamount field.
    pub basisamount: &'a str,
    /// The basisquantity field.
    pub basisquantity: &'a str,
    /// The actualAmount field.
    pub actual_amount: &'a str,
    /// The reasoncode field.
    pub reasoncode: &'a str,
    /// The reason field.
    pub reason: &'a str,
    /// The taxcalculatedamount field.
    pub taxcalculatedamount: &'a str,
    /// The taxtypecode field.
    pub taxtypecode: &'a str,
    /// The taxexemptionreason field.
    pub taxexemptionreason: &'a str,
    /// The taxbasisamount field.
    pub taxbasisamount: &'a str,
    /// The taxlinetotalbasisamount field.
    pub taxlinetotalbasisamount: &'a str,
    /// The taxallowancechargebasisamount field.
    pub taxallowancechargebasisamount: &'a str,
    /// The taxcategorycode field.
    pub taxcategorycode: &'a str,
    /// The taxexemptionreasoncode field.
    pub taxexemptionreasoncode: &'a str,
    /// The taxduedatetypecode field.
    pub taxduedatetypecode: &'a str,
    /// The taxrateapplicablepercent field.
    pub taxrateapplicablepercent: &'a str,
    /// The taxPointDate field.
    pub tax_point_date: &'a str,
}
impl Document {
    /// Read getDocumentAllowanceCharges in document order.
    pub fn get_document_allowance_charges(&self) -> Vec<DocumentAllowanceCharges<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradeAllowanceCharge")
            .into_iter()
            .map(|x| DocumentAllowanceCharges {
                chargeindicator: x.scalar("ChargeIndicator/Indicator"),
                sequencenumeric: x.scalar("SequenceNumeric"),
                calculationpercent: x.scalar("CalculationPercent"),
                basisamount: x.scalar("BasisAmount"),
                basisquantity: x.scalar("BasisQuantity"),
                actual_amount: x.scalar("ActualAmount"),
                reasoncode: x.scalar("ReasonCode"),
                reason: x.scalar("Reason"),
                taxcalculatedamount: x.scalar("CategoryTradeTax/CalculatedAmount"),
                taxtypecode: x.scalar("CategoryTradeTax/TypeCode"),
                taxexemptionreason: x.scalar("CategoryTradeTax/ExemptionReason"),
                taxbasisamount: x.scalar("CategoryTradeTax/BasisAmount"),
                taxlinetotalbasisamount: x.scalar("CategoryTradeTax/LineTotalBasisAmount"),
                taxallowancechargebasisamount: x.scalar("CategoryTradeTax/AllowanceChargeBasisAmount"),
                taxcategorycode: x.scalar("CategoryTradeTax/CategoryCode"),
                taxexemptionreasoncode: x.scalar("CategoryTradeTax/ExemptionReasonCode"),
                taxduedatetypecode: x.scalar("CategoryTradeTax/DueDateTypeCode"),
                taxrateapplicablepercent: x.scalar("CategoryTradeTax/RateApplicablePercent"),
                tax_point_date: x.scalar("CategoryTradeTax/TaxPointDate/DateString"),
            })
            .collect()
    }
}

/// Fields of getDocumentAllowanceCharge. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentAllowanceCharge<'a> {
    /// The actualAmount field.
    pub actual_amount: &'a str,
    /// The isCharge field.
    pub is_charge: &'a str,
    /// The taxCategoryCode field.
    pub tax_category_code: &'a str,
    /// The taxTypeCode field.
    pub tax_type_code: &'a str,
    /// The rateApplicablePercent field.
    pub rate_applicable_percent: &'a str,
    /// The sequence field.
    pub sequence: &'a str,
    /// The calculationPercent field.
    pub calculation_percent: &'a str,
    /// The basisAmount field.
    pub basis_amount: &'a str,
    /// The basisQuantity field.
    pub basis_quantity: &'a str,
    /// The basisQuantityUnitCode field.
    pub basis_quantity_unit_code: &'a str,
    /// The reasonCode field.
    pub reason_code: &'a str,
    /// The reason field.
    pub reason: &'a str,
}
impl Document {
    /// Read getDocumentAllowanceCharge in document order.
    pub fn get_document_allowance_charge(&self) -> Vec<DocumentAllowanceCharge<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradeAllowanceCharge")
            .into_iter()
            .map(|x| DocumentAllowanceCharge {
                actual_amount: x.scalar("ActualAmount"),
                is_charge: x.scalar("ChargeIndicator/Indicator"),
                tax_category_code: x.scalar("CategoryTradeTax/CategoryCode"),
                tax_type_code: x.scalar("CategoryTradeTax/TypeCode"),
                rate_applicable_percent: x.scalar("CategoryTradeTax/RateApplicablePercent"),
                sequence: x.scalar("SequenceNumeric"),
                calculation_percent: x.scalar("CalculationPercent"),
                basis_amount: x.scalar("BasisAmount"),
                basis_quantity: x.scalar("BasisQuantity"),
                basis_quantity_unit_code: x.scalar("BasisQuantity/@unitCode"),
                reason_code: x.scalar("ReasonCode"),
                reason: x.scalar("Reason"),
            })
            .collect()
    }
}

/// Fields of getDocumentLogisticsServiceCharge. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentLogisticsServiceCharge<'a> {
    /// The description field.
    pub description: &'a str,
    /// The appliedAmount field.
    pub applied_amount: &'a str,
    /// The taxTypeCodes field.
    pub tax_type_codes: Vec<&'a str>,
    /// The taxCategoryCodes field.
    pub tax_category_codes: Vec<&'a str>,
    /// The rateApplicablePercents field.
    pub rate_applicable_percents: Vec<&'a str>,
}
impl Document {
    /// Read getDocumentLogisticsServiceCharge in document order.
    pub fn get_document_logistics_service_charge(&self) -> Vec<DocumentLogisticsServiceCharge<'_>> {
        Element(&self.root)
            .all(
                "SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedLogisticsServiceCharge",
            )
            .into_iter()
            .map(|x| DocumentLogisticsServiceCharge {
                description: x.scalar("Description"),
                applied_amount: x.scalar("AppliedAmount"),
                tax_type_codes: x.texts("AppliedTradeTax/TypeCode"),
                tax_category_codes: x.texts("AppliedTradeTax/CategoryCode"),
                rate_applicable_percents: x.texts("AppliedTradeTax/RateApplicablePercent"),
            })
            .collect()
    }
}

/// Fields of getDocumentPaymentTerms. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPaymentTerms<'a> {
    /// The description field.
    pub description: &'a str,
    /// The directdebitmandateid field.
    pub directdebitmandateid: &'a str,
    /// The partialpaymentamount field.
    pub partialpaymentamount: &'a str,
    /// The dueDate field.
    pub due_date: &'a str,
}
impl Document {
    /// Read getDocumentPaymentTerms in document order.
    pub fn get_document_payment_terms(&self) -> Vec<DocumentPaymentTerms<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradePaymentTerms")
            .into_iter()
            .map(|x| DocumentPaymentTerms {
                description: x.scalar("Description"),
                directdebitmandateid: x.scalar("DirectDebitMandateID"),
                partialpaymentamount: x.scalar("PartialPaymentAmount"),
                due_date: x.scalar("DueDateDateTime/DateTimeString"),
            })
            .collect()
    }
}

/// Fields of getDocumentPaymentTerm. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPaymentTerm<'a> {
    /// The description field.
    pub description: &'a str,
    /// The dueDate field.
    pub due_date: &'a str,
    /// The directDebitMandateID field.
    pub direct_debit_mandate_id: &'a str,
}
impl Document {
    /// Read getDocumentPaymentTerm in document order.
    pub fn get_document_payment_term(&self) -> Vec<DocumentPaymentTerm<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradePaymentTerms")
            .into_iter()
            .map(|x| DocumentPaymentTerm {
                description: x.scalar("Description"),
                due_date: x.scalar("DueDateDateTime/DateTimeString"),
                direct_debit_mandate_id: x.scalar("DirectDebitMandateID"),
            })
            .collect()
    }
}

/// Fields of getDiscountTermsFromPaymentTerm. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DiscountTermsFromPaymentTerm<'a> {
    /// The calculationPercent field.
    pub calculation_percent: &'a str,
    /// The basisDateTime field.
    pub basis_date_time: &'a str,
    /// The basisPeriodMeasureValue field.
    pub basis_period_measure_value: &'a str,
    /// The basisPeriodMeasureUnitCode field.
    pub basis_period_measure_unit_code: &'a str,
    /// The basisAmount field.
    pub basis_amount: &'a str,
    /// The actualDiscountAmount field.
    pub actual_discount_amount: &'a str,
}
impl Document {
    /// Read getDiscountTermsFromPaymentTerm in document order.
    pub fn get_discount_terms_from_payment_term(&self) -> Vec<DiscountTermsFromPaymentTerm<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradePaymentTerms")
            .into_iter()
            .map(|x| DiscountTermsFromPaymentTerm {
                calculation_percent: x.scalar("ApplicableTradePaymentDiscountTerms/CalculationPercent"),
                basis_date_time: x.scalar("ApplicableTradePaymentDiscountTerms/BasisDateTime/DateTimeString"),
                basis_period_measure_value: x
                    .scalar("ApplicableTradePaymentDiscountTerms/BasisPeriodMeasure"),
                basis_period_measure_unit_code: x
                    .scalar("ApplicableTradePaymentDiscountTerms/BasisPeriodMeasure/@unitCode"),
                basis_amount: x.scalar("ApplicableTradePaymentDiscountTerms/BasisAmount"),
                actual_discount_amount: x.scalar("ApplicableTradePaymentDiscountTerms/ActualDiscountAmount"),
            })
            .collect()
    }
}

/// Fields of getPenaltyTermsFromPaymentTerm. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PenaltyTermsFromPaymentTerm<'a> {
    /// The calculationPercent field.
    pub calculation_percent: &'a str,
    /// The basisDateTime field.
    pub basis_date_time: &'a str,
    /// The basisPeriodMeasureValue field.
    pub basis_period_measure_value: &'a str,
    /// The basisPeriodMeasureUnitCode field.
    pub basis_period_measure_unit_code: &'a str,
    /// The basisAmount field.
    pub basis_amount: &'a str,
    /// The actualPenaltyAmount field.
    pub actual_penalty_amount: &'a str,
}
impl Document {
    /// Read getPenaltyTermsFromPaymentTerm in document order.
    pub fn get_penalty_terms_from_payment_term(&self) -> Vec<PenaltyTermsFromPaymentTerm<'_>> {
        Element(&self.root)
            .all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradePaymentTerms")
            .into_iter()
            .map(|x| PenaltyTermsFromPaymentTerm {
                calculation_percent: x.scalar("ApplicableTradePaymentPenaltyTerms/CalculationPercent"),
                basis_date_time: x.scalar("ApplicableTradePaymentPenaltyTerms/BasisDateTime/DateTimeString"),
                basis_period_measure_value: x.scalar("ApplicableTradePaymentPenaltyTerms/BasisPeriodMeasure"),
                basis_period_measure_unit_code: x
                    .scalar("ApplicableTradePaymentPenaltyTerms/BasisPeriodMeasure/@unitCode"),
                basis_amount: x.scalar("ApplicableTradePaymentPenaltyTerms/BasisAmount"),
                actual_penalty_amount: x.scalar("ApplicableTradePaymentPenaltyTerms/ActualPenaltyAmount"),
            })
            .collect()
    }
}

/// Fields of getDocumentReceivableSpecifiedTradeAccountingAccount. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentReceivableSpecifiedTradeAccountingAccount<'a> {
    /// The id field.
    pub id: &'a str,
    /// The typeCode field.
    pub type_code: &'a str,
}
impl Document {
    /// Read getDocumentReceivableSpecifiedTradeAccountingAccount in document order.
    pub fn get_document_receivable_specified_trade_accounting_account(
        &self,
    ) -> Vec<DocumentReceivableSpecifiedTradeAccountingAccount<'_>> {
        Element(&self.root).all("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/ReceivableSpecifiedTradeAccountingAccount").into_iter().map(|x|DocumentReceivableSpecifiedTradeAccountingAccount{
id:x.scalar("ID"),
type_code:x.scalar("TypeCode"),
}).collect()
    }
}

/// Fields of getDocumentSummation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentSummation<'a> {
    /// The grandTotalAmount field.
    pub grand_total_amount: &'a str,
    /// The duePayableAmount field.
    pub due_payable_amount: &'a str,
    /// The lineTotalAmount field.
    pub line_total_amount: &'a str,
    /// The chargeTotalAmount field.
    pub charge_total_amount: &'a str,
    /// The allowanceTotalAmount field.
    pub allowance_total_amount: &'a str,
    /// The taxBasisTotalAmount field.
    pub tax_basis_total_amount: &'a str,
    /// The taxTotalAmount field.
    pub tax_total_amount: &'a str,
    /// The roundingAmount field.
    pub rounding_amount: &'a str,
    /// The totalPrepaidAmount field.
    pub total_prepaid_amount: &'a str,
}
impl Document {
    /// Read getDocumentSummation in document order.
    pub fn get_document_summation(&self) -> DocumentSummation<'_> {
        let x = Element(&self.root);
        DocumentSummation{
grand_total_amount:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradeSettlementHeaderMonetarySummation/GrandTotalAmount"),
due_payable_amount:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradeSettlementHeaderMonetarySummation/DuePayableAmount"),
line_total_amount:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradeSettlementHeaderMonetarySummation/LineTotalAmount"),
charge_total_amount:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradeSettlementHeaderMonetarySummation/ChargeTotalAmount"),
allowance_total_amount:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradeSettlementHeaderMonetarySummation/AllowanceTotalAmount"),
tax_basis_total_amount:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradeSettlementHeaderMonetarySummation/TaxBasisTotalAmount"),
tax_total_amount:x.scalar("taxTotal"),
rounding_amount:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradeSettlementHeaderMonetarySummation/RoundingAmount"),
total_prepaid_amount:x.scalar("SupplyChainTradeTransaction/ApplicableHeaderTradeSettlement/SpecifiedTradeSettlementHeaderMonetarySummation/TotalPrepaidAmount"),
}
    }
}

/// Fields of getDocumentPositionGenerals. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionGenerals<'a> {
    /// The lineId field.
    pub line_id: &'a str,
    /// The lineStatusCode field.
    pub line_status_code: &'a str,
    /// The lineStatusReasonCode field.
    pub line_status_reason_code: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionGenerals in document order.
    pub fn get_document_position_generals(self) -> DocumentPositionGenerals<'a> {
        let x = self;
        DocumentPositionGenerals {
            line_id: x.scalar("AssociatedDocumentLineDocument/LineID"),
            line_status_code: x.scalar("AssociatedDocumentLineDocument/LineStatusCode"),
            line_status_reason_code: x.scalar("AssociatedDocumentLineDocument/LineStatusReasonCode"),
        }
    }
}

/// Fields of getDocumentPositionNote. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionNote<'a> {
    /// The content field.
    pub content: &'a str,
    /// The contentCode field.
    pub content_code: &'a str,
    /// The subjectCode field.
    pub subject_code: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionNote in document order.
    pub fn get_document_position_note(self) -> Vec<DocumentPositionNote<'a>> {
        self.all("AssociatedDocumentLineDocument/IncludedNote")
            .into_iter()
            .map(|x| DocumentPositionNote {
                content: x.scalar("Content"),
                content_code: x.scalar("ContentCode"),
                subject_code: x.scalar("SubjectCode"),
            })
            .collect()
    }
}

/// Fields of getDocumentPositionProductDetails. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionProductDetails<'a> {
    /// The name field.
    pub name: &'a str,
    /// The description field.
    pub description: &'a str,
    /// The sellerAssignedID field.
    pub seller_assigned_id: &'a str,
    /// The buyerAssignedID field.
    pub buyer_assigned_id: &'a str,
    /// The globalIDType field.
    pub global_idtype: &'a str,
    /// The globalID field.
    pub global_id: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionProductDetails in document order.
    pub fn get_document_position_product_details(self) -> DocumentPositionProductDetails<'a> {
        let x = self;
        DocumentPositionProductDetails {
            name: x.scalar("SpecifiedTradeProduct/Name"),
            description: x.scalar("SpecifiedTradeProduct/Description"),
            seller_assigned_id: x.scalar("SpecifiedTradeProduct/SellerAssignedID"),
            buyer_assigned_id: x.scalar("SpecifiedTradeProduct/BuyerAssignedID"),
            global_idtype: x.scalar("SpecifiedTradeProduct/GlobalID/@schemeID"),
            global_id: x.scalar("SpecifiedTradeProduct/GlobalID"),
        }
    }
}

/// Fields of getDocumentPositionProductDetailsExt. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionProductDetailsExt<'a> {
    /// The name field.
    pub name: &'a str,
    /// The description field.
    pub description: &'a str,
    /// The sellerAssignedID field.
    pub seller_assigned_id: &'a str,
    /// The buyerAssignedID field.
    pub buyer_assigned_id: &'a str,
    /// The globalIDType field.
    pub global_idtype: &'a str,
    /// The globalID field.
    pub global_id: &'a str,
    /// The industryAssignedID field.
    pub industry_assigned_id: &'a str,
    /// The modelID field.
    pub model_id: &'a str,
    /// The batchID field.
    pub batch_id: &'a str,
    /// The brandName field.
    pub brand_name: &'a str,
    /// The modelName field.
    pub model_name: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionProductDetailsExt in document order.
    pub fn get_document_position_product_details_ext(self) -> DocumentPositionProductDetailsExt<'a> {
        let x = self;
        DocumentPositionProductDetailsExt {
            name: x.scalar("SpecifiedTradeProduct/Name"),
            description: x.scalar("SpecifiedTradeProduct/Description"),
            seller_assigned_id: x.scalar("SpecifiedTradeProduct/SellerAssignedID"),
            buyer_assigned_id: x.scalar("SpecifiedTradeProduct/BuyerAssignedID"),
            global_idtype: x.scalar("SpecifiedTradeProduct/GlobalID/@schemeID"),
            global_id: x.scalar("SpecifiedTradeProduct/GlobalID"),
            industry_assigned_id: x.scalar("SpecifiedTradeProduct/IndustryAssignedID"),
            model_id: x.scalar("SpecifiedTradeProduct/ModelID"),
            batch_id: x.scalar("SpecifiedTradeProduct/BatchID"),
            brand_name: x.scalar("SpecifiedTradeProduct/BrandName"),
            model_name: x.scalar("SpecifiedTradeProduct/ModelName"),
        }
    }
}

/// Fields of getDocumentPositionProductCharacteristic. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionProductCharacteristic<'a> {
    /// The description field.
    pub description: &'a str,
    /// The value field.
    pub value: &'a str,
    /// The typeCode field.
    pub type_code: &'a str,
    /// The valueMeasure field.
    pub value_measure: &'a str,
    /// The valueMeasureUnitCode field.
    pub value_measure_unit_code: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionProductCharacteristic in document order.
    pub fn get_document_position_product_characteristic(
        self,
    ) -> Vec<DocumentPositionProductCharacteristic<'a>> {
        self.all("SpecifiedTradeProduct/ApplicableProductCharacteristic")
            .into_iter()
            .map(|x| DocumentPositionProductCharacteristic {
                description: x.scalar("Description"),
                value: x.scalar("Value"),
                type_code: x.scalar("TypeCode"),
                value_measure: x.scalar("ValueMeasure"),
                value_measure_unit_code: x.scalar("ValueMeasure/@unitCode"),
            })
            .collect()
    }
}

/// Fields of getDocumentPositionProductClassification. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionProductClassification<'a> {
    /// The classCode field.
    pub class_code: &'a str,
    /// The className field.
    pub class_name: &'a str,
    /// The listID field.
    pub list_id: &'a str,
    /// The listVersionID field.
    pub list_version_id: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionProductClassification in document order.
    pub fn get_document_position_product_classification(
        self,
    ) -> Vec<DocumentPositionProductClassification<'a>> {
        self.all("SpecifiedTradeProduct/DesignatedProductClassification")
            .into_iter()
            .map(|x| DocumentPositionProductClassification {
                class_code: x.scalar("ClassCode"),
                class_name: x.scalar("ClassName"),
                list_id: x.scalar("ClassCode/@listID"),
                list_version_id: x.scalar("ClassCode/@listVersionID"),
            })
            .collect()
    }
}

/// Fields of getDocumentPositionReferencedProduct. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionReferencedProduct<'a> {
    /// The name field.
    pub name: &'a str,
    /// The description field.
    pub description: &'a str,
    /// The sellerAssignedID field.
    pub seller_assigned_id: &'a str,
    /// The buyerAssignedID field.
    pub buyer_assigned_id: &'a str,
    /// The globalID field.
    pub global_id: Vec<&'a str>,
    /// The unitQuantity field.
    pub unit_quantity: &'a str,
    /// The unitCode field.
    pub unit_code: &'a str,
    /// The industryAssignedID field.
    pub industry_assigned_id: &'a str,
    /// The globalIDType field.
    pub global_idtype: Vec<&'a str>,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionReferencedProduct in document order.
    pub fn get_document_position_referenced_product(self) -> Vec<DocumentPositionReferencedProduct<'a>> {
        self.all("SpecifiedTradeProduct/IncludedReferencedProduct")
            .into_iter()
            .map(|x| DocumentPositionReferencedProduct {
                name: x.scalar("Name"),
                description: x.scalar("Description"),
                seller_assigned_id: x.scalar("SellerAssignedID"),
                buyer_assigned_id: x.scalar("BuyerAssignedID"),
                global_id: x.texts("GlobalID"),
                unit_quantity: x.scalar("UnitQuantity"),
                unit_code: x.scalar("UnitQuantity/@unitCode"),
                industry_assigned_id: x.scalar("IndustryAssignedID"),
                global_idtype: x.texts("GlobalID/@schemeID"),
            })
            .collect()
    }
}

/// Fields of getDocumentPositionProductOriginTradeCountry. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionProductOriginTradeCountry<'a> {
    /// The country field.
    pub country: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionProductOriginTradeCountry in document order.
    pub fn get_document_position_product_origin_trade_country(
        self,
    ) -> DocumentPositionProductOriginTradeCountry<'a> {
        let x = self;
        DocumentPositionProductOriginTradeCountry {
            country: x.scalar("SpecifiedTradeProduct/OriginTradeCountry/ID"),
        }
    }
}

/// Fields of getDocumentPositionSellerOrderReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionSellerOrderReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The lineId field.
    pub line_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionSellerOrderReferencedDocument in document order.
    pub fn get_document_position_seller_order_referenced_document(
        self,
    ) -> DocumentPositionSellerOrderReferencedDocument<'a> {
        let x = self;
        DocumentPositionSellerOrderReferencedDocument{
issuer_assigned_id:x.scalar("SpecifiedLineTradeAgreement/SellerOrderReferencedDocument/IssuerAssignedID"),
line_id:x.scalar("SpecifiedLineTradeAgreement/SellerOrderReferencedDocument/LineID"),
issue_date:x.scalar("SpecifiedLineTradeAgreement/SellerOrderReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentPositionBuyerOrderReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionBuyerOrderReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The lineId field.
    pub line_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionBuyerOrderReferencedDocument in document order.
    pub fn get_document_position_buyer_order_referenced_document(
        self,
    ) -> DocumentPositionBuyerOrderReferencedDocument<'a> {
        let x = self;
        DocumentPositionBuyerOrderReferencedDocument{
issuer_assigned_id:x.scalar("SpecifiedLineTradeAgreement/BuyerOrderReferencedDocument/IssuerAssignedID"),
line_id:x.scalar("SpecifiedLineTradeAgreement/BuyerOrderReferencedDocument/LineID"),
issue_date:x.scalar("SpecifiedLineTradeAgreement/BuyerOrderReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentPositionQuotationReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionQuotationReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The lineId field.
    pub line_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionQuotationReferencedDocument in document order.
    pub fn get_document_position_quotation_referenced_document(
        self,
    ) -> DocumentPositionQuotationReferencedDocument<'a> {
        let x = self;
        DocumentPositionQuotationReferencedDocument{
issuer_assigned_id:x.scalar("SpecifiedLineTradeAgreement/QuotationReferencedDocument/IssuerAssignedID"),
line_id:x.scalar("SpecifiedLineTradeAgreement/QuotationReferencedDocument/LineID"),
issue_date:x.scalar("SpecifiedLineTradeAgreement/QuotationReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentPositionContractReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionContractReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The lineId field.
    pub line_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionContractReferencedDocument in document order.
    pub fn get_document_position_contract_referenced_document(
        self,
    ) -> DocumentPositionContractReferencedDocument<'a> {
        let x = self;
        DocumentPositionContractReferencedDocument{
issuer_assigned_id:x.scalar("SpecifiedLineTradeAgreement/ContractReferencedDocument/IssuerAssignedID"),
line_id:x.scalar("SpecifiedLineTradeAgreement/ContractReferencedDocument/LineID"),
issue_date:x.scalar("SpecifiedLineTradeAgreement/ContractReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentPositionAdditionalReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionAdditionalReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The typeCode field.
    pub type_code: &'a str,
    /// The uriId field.
    pub uri_id: &'a str,
    /// The lineId field.
    pub line_id: &'a str,
    /// The name field.
    pub name: Vec<&'a str>,
    /// The refTypeCode field.
    pub ref_type_code: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
    /// The binaryDataFilename field.
    pub binary_data_filename: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionAdditionalReferencedDocument in document order.
    pub fn get_document_position_additional_referenced_document(
        self,
    ) -> Vec<DocumentPositionAdditionalReferencedDocument<'a>> {
        self.all("SpecifiedLineTradeAgreement/AdditionalReferencedDocument")
            .into_iter()
            .map(|x| DocumentPositionAdditionalReferencedDocument {
                issuer_assigned_id: x.scalar("IssuerAssignedID"),
                type_code: x.scalar("TypeCode"),
                uri_id: x.scalar("URIID"),
                line_id: x.scalar("LineID"),
                name: x.texts("Name"),
                ref_type_code: x.scalar("ReferenceTypeCode"),
                issue_date: x.scalar("FormattedIssueDateTime/DateTimeString"),
                binary_data_filename: x.scalar("AttachmentBinaryObject/@filename"),
            })
            .collect()
    }
}

/// Fields of getDocumentPositionUltimateCustomerOrderReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionUltimateCustomerOrderReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The lineId field.
    pub line_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionUltimateCustomerOrderReferencedDocument in document order.
    pub fn get_document_position_ultimate_customer_order_referenced_document(
        self,
    ) -> Vec<DocumentPositionUltimateCustomerOrderReferencedDocument<'a>> {
        self.all("SpecifiedLineTradeAgreement/UltimateCustomerOrderReferencedDocument")
            .into_iter()
            .map(|x| DocumentPositionUltimateCustomerOrderReferencedDocument {
                issuer_assigned_id: x.scalar("IssuerAssignedID"),
                line_id: x.scalar("LineID"),
                issue_date: x.scalar("FormattedIssueDateTime/DateTimeString"),
            })
            .collect()
    }
}

/// Fields of getDocumentPositionGrossPrice. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionGrossPrice<'a> {
    /// The amount field.
    pub amount: &'a str,
    /// The basisQuantity field.
    pub basis_quantity: &'a str,
    /// The basisQuantityUnitCode field.
    pub basis_quantity_unit_code: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionGrossPrice in document order.
    pub fn get_document_position_gross_price(self) -> DocumentPositionGrossPrice<'a> {
        let x = self;
        DocumentPositionGrossPrice {
            amount: x.scalar("SpecifiedLineTradeAgreement/GrossPriceProductTradePrice/ChargeAmount"),
            basis_quantity: x.scalar("SpecifiedLineTradeAgreement/GrossPriceProductTradePrice/BasisQuantity"),
            basis_quantity_unit_code: x
                .scalar("SpecifiedLineTradeAgreement/GrossPriceProductTradePrice/BasisQuantity/@unitCode"),
        }
    }
}

/// Fields of getDocumentPositionGrossPriceAllowanceCharge. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionGrossPriceAllowanceCharge<'a> {
    /// The actualAmount field.
    pub actual_amount: &'a str,
    /// The isCharge field.
    pub is_charge: &'a str,
    /// The calculationPercent field.
    pub calculation_percent: &'a str,
    /// The basisAmount field.
    pub basis_amount: &'a str,
    /// The reason field.
    pub reason: &'a str,
    /// The taxTypeCode field.
    pub tax_type_code: &'a str,
    /// The taxCategoryCode field.
    pub tax_category_code: &'a str,
    /// The rateApplicablePercent field.
    pub rate_applicable_percent: &'a str,
    /// The sequence field.
    pub sequence: &'a str,
    /// The basisQuantity field.
    pub basis_quantity: &'a str,
    /// The basisQuantityUnitCode field.
    pub basis_quantity_unit_code: &'a str,
    /// The reasonCode field.
    pub reason_code: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionGrossPriceAllowanceCharge in document order.
    pub fn get_document_position_gross_price_allowance_charge(
        self,
    ) -> Vec<DocumentPositionGrossPriceAllowanceCharge<'a>> {
        self.all("SpecifiedLineTradeAgreement/GrossPriceProductTradePrice/AppliedTradeAllowanceCharge")
            .into_iter()
            .map(|x| DocumentPositionGrossPriceAllowanceCharge {
                actual_amount: x.scalar("ActualAmount"),
                is_charge: x.scalar("ChargeIndicator/Indicator"),
                calculation_percent: x.scalar("CalculationPercent"),
                basis_amount: x.scalar("BasisAmount"),
                reason: x.scalar("Reason"),
                tax_type_code: x.scalar("CategoryTradeTax/TypeCode"),
                tax_category_code: x.scalar("CategoryTradeTax/CategoryCode"),
                rate_applicable_percent: x.scalar("CategoryTradeTax/RateApplicablePercent"),
                sequence: x.scalar("SequenceNumeric"),
                basis_quantity: x.scalar("BasisQuantity"),
                basis_quantity_unit_code: x.scalar("BasisQuantity/@unitCode"),
                reason_code: x.scalar("ReasonCode"),
            })
            .collect()
    }
}

/// Fields of getDocumentPositionNetPrice. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionNetPrice<'a> {
    /// The amount field.
    pub amount: &'a str,
    /// The basisQuantity field.
    pub basis_quantity: &'a str,
    /// The basisQuantityUnitCode field.
    pub basis_quantity_unit_code: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionNetPrice in document order.
    pub fn get_document_position_net_price(self) -> DocumentPositionNetPrice<'a> {
        let x = self;
        DocumentPositionNetPrice {
            amount: x.scalar("SpecifiedLineTradeAgreement/NetPriceProductTradePrice/ChargeAmount"),
            basis_quantity: x.scalar("SpecifiedLineTradeAgreement/NetPriceProductTradePrice/BasisQuantity"),
            basis_quantity_unit_code: x
                .scalar("SpecifiedLineTradeAgreement/NetPriceProductTradePrice/BasisQuantity/@unitCode"),
        }
    }
}

/// Fields of getDocumentPositionNetPriceTax. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionNetPriceTax<'a> {
    /// The categoryCode field.
    pub category_code: &'a str,
    /// The typeCode field.
    pub type_code: &'a str,
    /// The rateApplicablePercent field.
    pub rate_applicable_percent: &'a str,
    /// The calculatedAmount field.
    pub calculated_amount: &'a str,
    /// The exemptionReason field.
    pub exemption_reason: &'a str,
    /// The exemptionReasonCode field.
    pub exemption_reason_code: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionNetPriceTax in document order.
    pub fn get_document_position_net_price_tax(self) -> DocumentPositionNetPriceTax<'a> {
        let x = self;
        DocumentPositionNetPriceTax{
category_code:x.scalar("SpecifiedLineTradeAgreement/NetPriceProductTradePrice/IncludedTradeTax/CategoryCode"),
type_code:x.scalar("SpecifiedLineTradeAgreement/NetPriceProductTradePrice/IncludedTradeTax/TypeCode"),
rate_applicable_percent:x.scalar("SpecifiedLineTradeAgreement/NetPriceProductTradePrice/IncludedTradeTax/RateApplicablePercent"),
calculated_amount:x.scalar("SpecifiedLineTradeAgreement/NetPriceProductTradePrice/IncludedTradeTax/CalculatedAmount"),
exemption_reason:x.scalar("SpecifiedLineTradeAgreement/NetPriceProductTradePrice/IncludedTradeTax/ExemptionReason"),
exemption_reason_code:x.scalar("SpecifiedLineTradeAgreement/NetPriceProductTradePrice/IncludedTradeTax/ExemptionReasonCode"),
}
    }
}

/// Fields of getDocumentPositionQuantity. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionQuantity<'a> {
    /// The billedQuantity field.
    pub billed_quantity: &'a str,
    /// The billedQuantityUnitCode field.
    pub billed_quantity_unit_code: &'a str,
    /// The chargeFreeQuantity field.
    pub charge_free_quantity: &'a str,
    /// The chargeFreeQuantityUnitCpde field.
    pub charge_free_quantity_unit_cpde: &'a str,
    /// The packageQuantity field.
    pub package_quantity: &'a str,
    /// The packageQuantityUnitCode field.
    pub package_quantity_unit_code: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionQuantity in document order.
    pub fn get_document_position_quantity(self) -> DocumentPositionQuantity<'a> {
        let x = self;
        DocumentPositionQuantity {
            billed_quantity: x.scalar("SpecifiedLineTradeDelivery/BilledQuantity"),
            billed_quantity_unit_code: x.scalar("SpecifiedLineTradeDelivery/BilledQuantity/@unitCode"),
            charge_free_quantity: x.scalar("SpecifiedLineTradeDelivery/ChargeFreeQuantity"),
            charge_free_quantity_unit_cpde: x
                .scalar("SpecifiedLineTradeDelivery/ChargeFreeQuantity/@unitCode"),
            package_quantity: x.scalar("SpecifiedLineTradeDelivery/PackageQuantity"),
            package_quantity_unit_code: x.scalar("SpecifiedLineTradeDelivery/PackageQuantity/@unitCode"),
        }
    }
}

/// Fields of getDocumentPositionSupplyChainEvent. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionSupplyChainEvent<'a> {
    /// The date field.
    pub date: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionSupplyChainEvent in document order.
    pub fn get_document_position_supply_chain_event(self) -> DocumentPositionSupplyChainEvent<'a> {
        let x = self;
        DocumentPositionSupplyChainEvent {
            date: x.scalar(
                "SpecifiedLineTradeDelivery/ActualDeliverySupplyChainEvent/OccurrenceDateTime/DateTimeString",
            ),
        }
    }
}

/// Fields of getDocumentPositionDespatchAdviceReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionDespatchAdviceReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The lineId field.
    pub line_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionDespatchAdviceReferencedDocument in document order.
    pub fn get_document_position_despatch_advice_referenced_document(
        self,
    ) -> DocumentPositionDespatchAdviceReferencedDocument<'a> {
        let x = self;
        DocumentPositionDespatchAdviceReferencedDocument{
issuer_assigned_id:x.scalar("SpecifiedLineTradeDelivery/DespatchAdviceReferencedDocument/IssuerAssignedID"),
line_id:x.scalar("SpecifiedLineTradeDelivery/DespatchAdviceReferencedDocument/LineID"),
issue_date:x.scalar("SpecifiedLineTradeDelivery/DespatchAdviceReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentPositionReceivingAdviceReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionReceivingAdviceReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The lineId field.
    pub line_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionReceivingAdviceReferencedDocument in document order.
    pub fn get_document_position_receiving_advice_referenced_document(
        self,
    ) -> DocumentPositionReceivingAdviceReferencedDocument<'a> {
        let x = self;
        DocumentPositionReceivingAdviceReferencedDocument{
issuer_assigned_id:x.scalar("SpecifiedLineTradeDelivery/ReceivingAdviceReferencedDocument/IssuerAssignedID"),
line_id:x.scalar("SpecifiedLineTradeDelivery/ReceivingAdviceReferencedDocument/LineID"),
issue_date:x.scalar("SpecifiedLineTradeDelivery/ReceivingAdviceReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentPositionDeliveryNoteReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionDeliveryNoteReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The lineId field.
    pub line_id: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionDeliveryNoteReferencedDocument in document order.
    pub fn get_document_position_delivery_note_referenced_document(
        self,
    ) -> DocumentPositionDeliveryNoteReferencedDocument<'a> {
        let x = self;
        DocumentPositionDeliveryNoteReferencedDocument{
issuer_assigned_id:x.scalar("SpecifiedLineTradeDelivery/DeliveryNoteReferencedDocument/IssuerAssignedID"),
line_id:x.scalar("SpecifiedLineTradeDelivery/DeliveryNoteReferencedDocument/LineID"),
issue_date:x.scalar("SpecifiedLineTradeDelivery/DeliveryNoteReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentPositionTax. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionTax<'a> {
    /// The categoryCode field.
    pub category_code: &'a str,
    /// The typeCode field.
    pub type_code: &'a str,
    /// The rateApplicablePercent field.
    pub rate_applicable_percent: &'a str,
    /// The calculatedAmount field.
    pub calculated_amount: &'a str,
    /// The exemptionReason field.
    pub exemption_reason: &'a str,
    /// The exemptionReasonCode field.
    pub exemption_reason_code: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionTax in document order.
    pub fn get_document_position_tax(self) -> Vec<DocumentPositionTax<'a>> {
        self.all("SpecifiedLineTradeSettlement/ApplicableTradeTax")
            .into_iter()
            .map(|x| DocumentPositionTax {
                category_code: x.scalar("CategoryCode"),
                type_code: x.scalar("TypeCode"),
                rate_applicable_percent: x.scalar("RateApplicablePercent"),
                calculated_amount: x.scalar("CalculatedAmount"),
                exemption_reason: x.scalar("ExemptionReason"),
                exemption_reason_code: x.scalar("ExemptionReasonCode"),
            })
            .collect()
    }
}

/// Fields of getDocumentPositionBillingPeriod. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionBillingPeriod<'a> {
    /// The startDate field.
    pub start_date: &'a str,
    /// The endDate field.
    pub end_date: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionBillingPeriod in document order.
    pub fn get_document_position_billing_period(self) -> DocumentPositionBillingPeriod<'a> {
        let x = self;
        DocumentPositionBillingPeriod {
            start_date: x
                .scalar("SpecifiedLineTradeSettlement/BillingSpecifiedPeriod/StartDateTime/DateTimeString"),
            end_date: x
                .scalar("SpecifiedLineTradeSettlement/BillingSpecifiedPeriod/EndDateTime/DateTimeString"),
        }
    }
}

/// Fields of getDocumentPositionAllowanceCharge. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionAllowanceCharge<'a> {
    /// The actualAmount field.
    pub actual_amount: &'a str,
    /// The isCharge field.
    pub is_charge: &'a str,
    /// The calculationPercent field.
    pub calculation_percent: &'a str,
    /// The basisAmount field.
    pub basis_amount: &'a str,
    /// The reason field.
    pub reason: &'a str,
    /// The taxTypeCode field.
    pub tax_type_code: &'a str,
    /// The taxCategoryCode field.
    pub tax_category_code: &'a str,
    /// The rateApplicablePercent field.
    pub rate_applicable_percent: &'a str,
    /// The sequence field.
    pub sequence: &'a str,
    /// The basisQuantity field.
    pub basis_quantity: &'a str,
    /// The basisQuantityUnitCode field.
    pub basis_quantity_unit_code: &'a str,
    /// The reasonCode field.
    pub reason_code: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionAllowanceCharge in document order.
    pub fn get_document_position_allowance_charge(self) -> Vec<DocumentPositionAllowanceCharge<'a>> {
        self.all("SpecifiedLineTradeSettlement/SpecifiedTradeAllowanceCharge")
            .into_iter()
            .map(|x| DocumentPositionAllowanceCharge {
                actual_amount: x.scalar("ActualAmount"),
                is_charge: x.scalar("ChargeIndicator/Indicator"),
                calculation_percent: x.scalar("CalculationPercent"),
                basis_amount: x.scalar("BasisAmount"),
                reason: x.scalar("Reason"),
                tax_type_code: x.scalar("CategoryTradeTax/TypeCode"),
                tax_category_code: x.scalar("CategoryTradeTax/CategoryCode"),
                rate_applicable_percent: x.scalar("CategoryTradeTax/RateApplicablePercent"),
                sequence: x.scalar("SequenceNumeric"),
                basis_quantity: x.scalar("BasisQuantity"),
                basis_quantity_unit_code: x.scalar("BasisQuantity/@unitCode"),
                reason_code: x.scalar("ReasonCode"),
            })
            .collect()
    }
}

/// Fields of getDocumentPositionAllowanceCharge2. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionAllowanceCharge2<'a> {
    /// The actualAmount field.
    pub actual_amount: &'a str,
    /// The isCharge field.
    pub is_charge: &'a str,
    /// The calculationPercent field.
    pub calculation_percent: &'a str,
    /// The basisAmount field.
    pub basis_amount: &'a str,
    /// The reasonCode field.
    pub reason_code: &'a str,
    /// The reason field.
    pub reason: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionAllowanceCharge2 in document order.
    pub fn get_document_position_allowance_charge2(self) -> Vec<DocumentPositionAllowanceCharge2<'a>> {
        self.all("SpecifiedLineTradeSettlement/SpecifiedTradeAllowanceCharge")
            .into_iter()
            .map(|x| DocumentPositionAllowanceCharge2 {
                actual_amount: x.scalar("ActualAmount"),
                is_charge: x.scalar("ChargeIndicator/Indicator"),
                calculation_percent: x.scalar("CalculationPercent"),
                basis_amount: x.scalar("BasisAmount"),
                reason_code: x.scalar("ReasonCode"),
                reason: x.scalar("Reason"),
            })
            .collect()
    }
}

/// Fields of getDocumentPositionLineSummation. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionLineSummation<'a> {
    /// The lineTotalAmount field.
    pub line_total_amount: &'a str,
    /// The totalAllowanceChargeAmount field.
    pub total_allowance_charge_amount: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionLineSummation in document order.
    pub fn get_document_position_line_summation(self) -> DocumentPositionLineSummation<'a> {
        let x = self;
        DocumentPositionLineSummation {
            line_total_amount: x.scalar(
                "SpecifiedLineTradeSettlement/SpecifiedTradeSettlementLineMonetarySummation/LineTotalAmount",
            ),
            total_allowance_charge_amount: "0",
        }
    }
}

/// Fields of getDocumentPositionLineSummationSimple. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionLineSummationSimple<'a> {
    /// The lineTotalAmount field.
    pub line_total_amount: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionLineSummationSimple in document order.
    pub fn get_document_position_line_summation_simple(self) -> DocumentPositionLineSummationSimple<'a> {
        let x = self;
        DocumentPositionLineSummationSimple {
            line_total_amount: x.scalar(
                "SpecifiedLineTradeSettlement/SpecifiedTradeSettlementLineMonetarySummation/LineTotalAmount",
            ),
        }
    }
}

/// Fields of getDocumentPositionLineSummationExt. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionLineSummationExt<'a> {
    /// The lineTotalAmount field.
    pub line_total_amount: &'a str,
    /// The chargeTotalAmount field.
    pub charge_total_amount: &'a str,
    /// The allowanceTotalAmount field.
    pub allowance_total_amount: &'a str,
    /// The taxTotalAmount field.
    pub tax_total_amount: &'a str,
    /// The grandTotalAmount field.
    pub grand_total_amount: &'a str,
    /// The totalAllowanceChargeAmount field.
    pub total_allowance_charge_amount: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionLineSummationExt in document order.
    pub fn get_document_position_line_summation_ext(self) -> DocumentPositionLineSummationExt<'a> {
        let x = self;
        DocumentPositionLineSummationExt{
line_total_amount:x.scalar("SpecifiedLineTradeSettlement/SpecifiedTradeSettlementLineMonetarySummation/LineTotalAmount"),
charge_total_amount:x.scalar("SpecifiedLineTradeSettlement/SpecifiedTradeSettlementLineMonetarySummation/ChargeTotalAmount"),
allowance_total_amount:x.scalar("SpecifiedLineTradeSettlement/SpecifiedTradeSettlementLineMonetarySummation/AllowanceTotalAmount"),
tax_total_amount:x.scalar("SpecifiedLineTradeSettlement/SpecifiedTradeSettlementLineMonetarySummation/TaxTotalAmount"),
grand_total_amount:x.scalar("SpecifiedLineTradeSettlement/SpecifiedTradeSettlementLineMonetarySummation/GrandTotalAmount"),
total_allowance_charge_amount:x.scalar("SpecifiedLineTradeSettlement/SpecifiedTradeSettlementLineMonetarySummation/TotalAllowanceChargeAmount"),
}
    }
}

/// Fields of getDocumentPositionInvoiceReferencedDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionInvoiceReferencedDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The lineid field.
    pub lineid: &'a str,
    /// The typeCode field.
    pub type_code: &'a str,
    /// The issueDate field.
    pub issue_date: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionInvoiceReferencedDocument in document order.
    pub fn get_document_position_invoice_referenced_document(
        self,
    ) -> DocumentPositionInvoiceReferencedDocument<'a> {
        let x = self;
        DocumentPositionInvoiceReferencedDocument{
issuer_assigned_id:x.scalar("SpecifiedLineTradeSettlement/InvoiceReferencedDocument/IssuerAssignedID"),
lineid:x.scalar("SpecifiedLineTradeSettlement/InvoiceReferencedDocument/LineID"),
type_code:x.scalar("SpecifiedLineTradeSettlement/InvoiceReferencedDocument/TypeCode"),
issue_date:x.scalar("SpecifiedLineTradeSettlement/InvoiceReferencedDocument/FormattedIssueDateTime/DateTimeString"),
}
    }
}

/// Fields of getDocumentPositionAdditionalReferencedObjDocument. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionAdditionalReferencedObjDocument<'a> {
    /// The issuerAssignedId field.
    pub issuer_assigned_id: &'a str,
    /// The typeCode field.
    pub type_code: &'a str,
    /// The refTypeCode field.
    pub ref_type_code: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionAdditionalReferencedObjDocument in document order.
    pub fn get_document_position_additional_referenced_obj_document(
        self,
    ) -> Vec<DocumentPositionAdditionalReferencedObjDocument<'a>> {
        self.all("SpecifiedLineTradeSettlement/AdditionalReferencedDocument")
            .into_iter()
            .map(|x| DocumentPositionAdditionalReferencedObjDocument {
                issuer_assigned_id: x.scalar("IssuerAssignedID"),
                type_code: x.scalar("TypeCode"),
                ref_type_code: x.scalar("ReferenceTypeCode"),
            })
            .collect()
    }
}

/// Fields of getDocumentPositionReceivableSpecifiedTradeAccountingAccount. Numeric and date values keep their XML text.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentPositionReceivableSpecifiedTradeAccountingAccount<'a> {
    /// The id field.
    pub id: &'a str,
    /// The typeCode field.
    pub type_code: &'a str,
}
impl<'a> Element<'a> {
    /// Read getDocumentPositionReceivableSpecifiedTradeAccountingAccount in document order.
    pub fn get_document_position_receivable_specified_trade_accounting_account(
        self,
    ) -> DocumentPositionReceivableSpecifiedTradeAccountingAccount<'a> {
        let x = self;
        DocumentPositionReceivableSpecifiedTradeAccountingAccount {
            id: x.scalar("SpecifiedLineTradeSettlement/ReceivableSpecifiedTradeAccountingAccount/ID"),
            type_code: x
                .scalar("SpecifiedLineTradeSettlement/ReceivableSpecifiedTradeAccountingAccount/TypeCode"),
        }
    }
}
