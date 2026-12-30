// Parent objects and replacement semantics observed in PHP builder sequences.
use super::Node;
impl Node {
    fn latest(&mut self, path: &str) -> Option<&mut Self> {
        let mut node = self;
        for key in path.split('/') {
            node = node.children.get_mut(key)?.last_mut()?;
        }
        Some(node)
    }
    pub(super) fn prepare(&mut self, name: &str, mask: u8, call: usize) -> bool {
        let parent = match name {
            "addDocumentSellerId"
            | "addDocumentSellerGlobalId"
            | "addDocumentSellerTaxRegistration"
            | "addDocumentSellerVATRegistrationNumber"
            | "addDocumentSellerTaxNumber"
            | "setDocumentSellerAddress"
            | "setDocumentSellerLegalOrganisation"
            | "setDocumentSellerContact"
            | "addDocumentSellerContact"
            | "setDocumentSellerCommunication" => {
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/01ram:SellerTradeParty"
            }
            "addDocumentBuyerId"
            | "addDocumentBuyerGlobalId"
            | "addDocumentBuyerTaxRegistration"
            | "addDocumentBuyerVATRegistrationNumber"
            | "addDocumentBuyerTaxNumber"
            | "setDocumentBuyerAddress"
            | "setDocumentBuyerLegalOrganisation"
            | "setDocumentBuyerContact"
            | "addDocumentBuyerContact"
            | "setDocumentBuyerCommunication" => {
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/02ram:BuyerTradeParty"
            }
            "addDocumentSellerTaxRepresentativeGlobalId"
            | "addDocumentSellerTaxRepresentativeTaxRegistration"
            | "setDocumentSellerTaxRepresentativeAddress"
            | "setDocumentSellerTaxRepresentativeLegalOrganisation"
            | "setDocumentSellerTaxRepresentativeContact"
            | "addDocumentSellerTaxRepresentativeContact" => {
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/05ram:SellerTaxRepresentativeTradeParty"
            }
            "addDocumentBuyerTaxRepresentativeGlobalId"
            | "addDocumentBuyerTaxRepresentativeTaxRegistration"
            | "setDocumentBuyerTaxRepresentativeAddress"
            | "setDocumentBuyerTaxRepresentativeLegalOrganisation"
            | "setDocumentBuyerTaxRepresentativeContact"
            | "addDocumentBuyerTaxRepresentativeContact" => {
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/04ram:BuyerTaxRepresentativeTradeParty"
            }
            "addDocumentProductEndUserGlobalId"
            | "addDocumentProductEndUserTaxRegistration"
            | "setDocumentProductEndUserAddress"
            | "setDocumentProductEndUserLegalOrganisation"
            | "setDocumentProductEndUserContact"
            | "addDocumentProductEndUserContact" => {
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/06ram:ProductEndUserTradeParty"
            }
            "addDocumentShipTolId"
            | "addDocumentShipToGlobalId"
            | "addDocumentShipToTaxRegistration"
            | "setDocumentShipToAddress"
            | "setDocumentShipToLegalOrganisation"
            | "setDocumentShipToContact"
            | "addDocumentShipToContact" => {
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/01ram:ShipToTradeParty"
            }
            "addDocumentUltimateShipToId"
            | "addDocumentUltimateShipToGlobalId"
            | "addDocumentUltimateShipToTaxRegistration"
            | "setDocumentUltimateShipToAddress"
            | "setDocumentUltimateShipToLegalOrganisation"
            | "setDocumentUltimateShipToContact"
            | "addDocumentUltimateShipToContact" => {
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/02ram:UltimateShipToTradeParty"
            }
            "addDocumentShipFromId"
            | "addDocumentShipFromGlobalId"
            | "addDocumentShipFromTaxRegistration"
            | "setDocumentShipFromAddress"
            | "setDocumentShipFromLegalOrganisation"
            | "setDocumentShipFromContact"
            | "addDocumentShipFromContact" => {
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/03ram:ShipFromTradeParty"
            }
            "addDocumentInvoicerId"
            | "addDocumentInvoicerGlobalId"
            | "addDocumentInvoicerTaxRegistration"
            | "setDocumentInvoicerAddress"
            | "setDocumentInvoicerLegalOrganisation"
            | "setDocumentInvoicerContact"
            | "addDocumentInvoicerContact" => {
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/05ram:InvoicerTradeParty"
            }
            "addDocumentInvoiceeId"
            | "addDocumentInvoiceeGlobalId"
            | "addDocumentInvoiceeTaxRegistration"
            | "setDocumentInvoiceeAddress"
            | "setDocumentInvoiceeLegalOrganisation"
            | "setDocumentInvoiceeContact"
            | "addDocumentInvoiceeContact" => {
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/06ram:InvoiceeTradeParty"
            }
            "addDocumentPayeeId"
            | "addDocumentPayeeGlobalId"
            | "addDocumentPayeeTaxRegistration"
            | "setDocumentPayeeAddress"
            | "setDocumentPayeeLegalOrganisation"
            | "setDocumentPayeeContact"
            | "addDocumentPayeeContact" => {
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/07ram:PayeeTradeParty"
            }
            "addDiscountTermsToPaymentTerms" | "addPenaltyTermsToPaymentTerms" => {
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/15ram:SpecifiedTradePaymentTerms"
            }
            "setDocumentPositionNote"
            | "setDocumentPositionSellerOrderReferencedDocument"
            | "setDocumentPositionBuyerOrderReferencedDocument"
            | "setDocumentPositionQuotationReferencedDocument"
            | "setDocumentPositionContractReferencedDocument"
            | "addDocumentPositionAdditionalReferencedDocument"
            | "addDocumentPositionUltimateCustomerOrderReferencedDocument"
            | "setDocumentPositionQuantity"
            | "setDocumentPositionSupplyChainEvent"
            | "setDocumentPositionDespatchAdviceReferencedDocument"
            | "setDocumentPositionReceivingAdviceReferencedDocument"
            | "setDocumentPositionDeliveryNoteReferencedDocument"
            | "addDocumentPositionTax"
            | "setDocumentPositionBillingPeriod"
            | "addDocumentPositionAllowanceCharge"
            | "setDocumentPositionLineSummation"
            | "setDocumentPositionLineSummationExt"
            | "addDocumentPositionInvoiceReferencedDocument"
            | "addDocumentPositionAdditionalReferencedDocumentObj"
            | "addDocumentPositionAdditionalReferencedObjDocument"
            | "addDocumentPositionReceivableSpecifiedTradeAccountingAccount"
            | "setDocumentPositionProductDetails"
            | "setDocumentPositionGrossPrice"
            | "setDocumentPositionNetPrice"
            | "setDocumentPositionShipTo"
            | "setDocumentPositionUltimateShipTo" => {
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem"
            }
            "addDocumentPositionProductCharacteristic"
            | "addDocumentPositionProductClassification"
            | "addDocumentPositionReferencedProduct"
            | "setDocumentPositionProductOriginTradeCountry" => {
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/01ram:SpecifiedTradeProduct"
            }
            "addDocumentPositionGrossPriceAllowanceCharge" => {
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/02ram:SpecifiedLineTradeAgreement/06ram:GrossPriceProductTradePrice"
            }
            "setDocumentPositionNetPriceTax" => {
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/02ram:SpecifiedLineTradeAgreement/07ram:NetPriceProductTradePrice"
            }
            "addDocumentPositionShipToGlobalId"
            | "addDocumentPositionShipToTaxRegistration"
            | "setDocumentPositionShipToAddress"
            | "setDocumentPositionShipToLegalOrganisation"
            | "setDocumentPositionShipToContact"
            | "addDocumentPositionShipToContact" => {
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/03ram:SpecifiedLineTradeDelivery/04ram:ShipToTradeParty"
            }
            "addDocumentPositionUltimateShipToGlobalId"
            | "addDocumentPositionUltimateShipToTaxRegistration"
            | "setDocumentPositionUltimateShipToAddress"
            | "setDocumentPositionUltimateShipToLegalOrganisation"
            | "setDocumentPositionUltimateShipToContact"
            | "addDocumentPositionUltimateShipToContact" => {
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/03ram:SpecifiedLineTradeDelivery/05ram:UltimateShipToTradeParty"
            }
            _ => "",
        };
        if !parent.is_empty() && self.latest(parent).is_none() {
            return false;
        }
        let (path, empty) = match name {
            "addDocumentPaymentTerm" if mask != 16 => (
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/15ram:SpecifiedTradePaymentTerms",
                false,
            ),
            "addDocumentPositionAdditionalReferencedDocumentObj"
            | "addDocumentPositionAdditionalReferencedObjDocument"
                if mask != 16 =>
            {
                (
                    "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/04ram:SpecifiedLineTradeSettlement/05ram:AdditionalReferencedDocument",
                    false,
                )
            }
            "addDocumentPositionGrossPriceAllowanceCharge" if mask != 16 => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/02ram:SpecifiedLineTradeAgreement/06ram:GrossPriceProductTradePrice/02ram:AppliedTradeAllowanceCharge",
                false,
            ),
            "addDocumentPositionInvoiceReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/04ram:SpecifiedLineTradeSettlement/04ram:InvoiceReferencedDocument",
                false,
            ),
            "addDocumentPositionReceivableSpecifiedTradeAccountingAccount" if mask != 16 => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/04ram:SpecifiedLineTradeSettlement/06ram:ReceivableSpecifiedTradeAccountingAccount",
                false,
            ),
            "addDocumentPositionTax" if mask != 16 => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/04ram:SpecifiedLineTradeSettlement/00ram:ApplicableTradeTax",
                false,
            ),
            "addDocumentReceivableSpecifiedTradeAccountingAccount" if mask != 16 => (
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/19ram:ReceivableSpecifiedTradeAccountingAccount",
                false,
            ),
            "setDocumentBuyer" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/02ram:BuyerTradeParty",
                false,
            ),
            "setDocumentBuyerOrderReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/09ram:BuyerOrderReferencedDocument",
                false,
            ),
            "setDocumentBuyerTaxRepresentativeTradeParty" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/04ram:BuyerTaxRepresentativeTradeParty",
                false,
            ),
            "setDocumentContractReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/11ram:ContractReferencedDocument",
                false,
            ),
            "setDocumentDeliveryNoteReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/07ram:DeliveryNoteReferencedDocument",
                false,
            ),
            "setDocumentDespatchAdviceReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/05ram:DespatchAdviceReferencedDocument",
                false,
            ),
            "setDocumentInvoiceReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/18ram:InvoiceReferencedDocument",
                false,
            ),
            "setDocumentInvoicee" => (
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/06ram:InvoiceeTradeParty",
                false,
            ),
            "setDocumentInvoicer" => (
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/05ram:InvoicerTradeParty",
                false,
            ),
            "setDocumentPayee" => (
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/07ram:PayeeTradeParty",
                false,
            ),
            "setDocumentPositionBuyerOrderReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/02ram:SpecifiedLineTradeAgreement/02ram:BuyerOrderReferencedDocument",
                false,
            ),
            "setDocumentPositionContractReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/02ram:SpecifiedLineTradeAgreement/04ram:ContractReferencedDocument",
                false,
            ),
            "setDocumentPositionDeliveryNoteReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/03ram:SpecifiedLineTradeDelivery/09ram:DeliveryNoteReferencedDocument",
                false,
            ),
            "setDocumentPositionDespatchAdviceReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/03ram:SpecifiedLineTradeDelivery/07ram:DespatchAdviceReferencedDocument",
                false,
            ),
            "setDocumentPositionGrossPrice" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/02ram:SpecifiedLineTradeAgreement/06ram:GrossPriceProductTradePrice",
                false,
            ),
            "setDocumentPositionLineSummationExt" | "setDocumentPositionLineSummation" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/04ram:SpecifiedLineTradeSettlement/03ram:SpecifiedTradeSettlementLineMonetarySummation",
                false,
            ),
            "setDocumentPositionNetPrice" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/02ram:SpecifiedLineTradeAgreement/07ram:NetPriceProductTradePrice",
                false,
            ),
            "setDocumentPositionNetPriceTax" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/02ram:SpecifiedLineTradeAgreement/07ram:NetPriceProductTradePrice/03ram:IncludedTradeTax",
                false,
            ),
            "setDocumentPositionNote" if mask != 16 => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/00ram:AssociatedDocumentLineDocument/04ram:IncludedNote",
                false,
            ),
            "setDocumentPositionProductDetails" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/01ram:SpecifiedTradeProduct",
                false,
            ),
            "setDocumentPositionQuotationReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/02ram:SpecifiedLineTradeAgreement/03ram:QuotationReferencedDocument",
                false,
            ),
            "setDocumentPositionReceivingAdviceReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/03ram:SpecifiedLineTradeDelivery/08ram:ReceivingAdviceReferencedDocument",
                false,
            ),
            "setDocumentPositionSellerOrderReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/02ram:SpecifiedLineTradeAgreement/01ram:SellerOrderReferencedDocument",
                false,
            ),
            "setDocumentPositionShipTo" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/03ram:SpecifiedLineTradeDelivery/04ram:ShipToTradeParty",
                true,
            ),
            "setDocumentPositionUltimateShipTo" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/03ram:SpecifiedLineTradeDelivery/05ram:UltimateShipToTradeParty",
                true,
            ),
            "setDocumentProcuringProject" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/14ram:SpecifiedProcuringProject",
                false,
            ),
            "setDocumentProductEndUser" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/06ram:ProductEndUserTradeParty",
                false,
            ),
            "setDocumentQuotationReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/10ram:QuotationReferencedDocument",
                false,
            ),
            "setDocumentReceivingAdviceReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/06ram:ReceivingAdviceReferencedDocument",
                false,
            ),
            "setDocumentSeller" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/01ram:SellerTradeParty",
                false,
            ),
            "setDocumentSellerOrderReferencedDocument" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/08ram:SellerOrderReferencedDocument",
                false,
            ),
            "setDocumentSellerTaxRepresentativeTradeParty" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/05ram:SellerTaxRepresentativeTradeParty",
                false,
            ),
            "setDocumentShipFrom" => (
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/03ram:ShipFromTradeParty",
                true,
            ),
            "setDocumentShipTo" => (
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/01ram:ShipToTradeParty",
                true,
            ),
            "setDocumentUltimateShipTo" => (
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/02ram:UltimateShipToTradeParty",
                true,
            ),
            "setDocumentSellerAddress" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/01ram:SellerTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentSellerLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/01ram:SellerTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            "setDocumentSellerCommunication" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/01ram:SellerTradeParty/08ram:URIUniversalCommunication",
                false,
            ),
            "setDocumentBuyerAddress" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/02ram:BuyerTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentBuyerLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/02ram:BuyerTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            "setDocumentBuyerCommunication" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/02ram:BuyerTradeParty/08ram:URIUniversalCommunication",
                false,
            ),
            "setDocumentSellerTaxRepresentativeAddress" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/05ram:SellerTaxRepresentativeTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentSellerTaxRepresentativeLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/05ram:SellerTaxRepresentativeTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            "setDocumentBuyerTaxRepresentativeAddress" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/04ram:BuyerTaxRepresentativeTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentBuyerTaxRepresentativeLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/04ram:BuyerTaxRepresentativeTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            "setDocumentProductEndUserAddress" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/06ram:ProductEndUserTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentProductEndUserLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/01ram:ApplicableHeaderTradeAgreement/06ram:ProductEndUserTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            "setDocumentShipToAddress" => (
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/01ram:ShipToTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentShipToLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/01ram:ShipToTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            "setDocumentUltimateShipToAddress" => (
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/02ram:UltimateShipToTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentUltimateShipToLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/02ram:UltimateShipToTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            "setDocumentShipFromAddress" => (
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/03ram:ShipFromTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentShipFromLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/02ram:ApplicableHeaderTradeDelivery/03ram:ShipFromTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            "setDocumentInvoicerAddress" => (
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/05ram:InvoicerTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentInvoicerLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/05ram:InvoicerTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            "setDocumentInvoiceeAddress" => (
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/06ram:InvoiceeTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentInvoiceeLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/06ram:InvoiceeTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            "setDocumentPayeeAddress" => (
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/07ram:PayeeTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentPayeeLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/03ram:ApplicableHeaderTradeSettlement/07ram:PayeeTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            "setDocumentPositionShipToAddress" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/03ram:SpecifiedLineTradeDelivery/04ram:ShipToTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentPositionShipToLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/03ram:SpecifiedLineTradeDelivery/04ram:ShipToTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            "setDocumentPositionUltimateShipToAddress" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/03ram:SpecifiedLineTradeDelivery/05ram:UltimateShipToTradeParty/07ram:PostalTradeAddress",
                false,
            ),
            "setDocumentPositionUltimateShipToLegalOrganisation" => (
                "02rsm:SupplyChainTradeTransaction/00ram:IncludedSupplyChainTradeLineItem/03ram:SpecifiedLineTradeDelivery/05ram:UltimateShipToTradeParty/05ram:SpecifiedLegalOrganization",
                false,
            ),
            _ => return true,
        };
        if let Some((group, key)) = path.rsplit_once('/')
            && let Some(n) = self.latest(group)
        {
            n.children.remove(key);
        }
        if empty {
            self.put(path, "", call);
        }
        true
    }
}
