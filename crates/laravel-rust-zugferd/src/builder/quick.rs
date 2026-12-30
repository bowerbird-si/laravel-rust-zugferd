use super::Builder;
use crate::{Error, Profile};
use std::collections::BTreeMap;
#[derive(Default)]
struct Vat {
    lines: f64,
    charges: f64,
    discounts: f64,
    reason: String,
    code: String,
}
/// Convenience invoice builder with an automatic VAT breakdown.
pub struct QuickDescriptor {
    /// Underlying invoice for additional fields.
    pub builder: Builder,
    groups: BTreeMap<[String; 3], Vat>,
    order: Vec<[String; 3]>,
    prepaid: f64,
}
fn money(v: f64) -> String {
    format!("{:.2}", (v * 100.).round() / 100.)
}
fn percent<'a>(c: &str, r: &'a str) -> &'a str {
    if c == "O" { "" } else { r }
}
impl QuickDescriptor {
    /// Start a descriptor for any supported profile.
    pub fn new(p: Profile) -> Self {
        Self {
            builder: Builder::new(p),
            groups: BTreeMap::new(),
            order: vec![],
            prepaid: 0.,
        }
    }
    fn group(&mut self, c: &str, t: &str, r: &str) -> &mut Vat {
        let k = [c.to_owned(), t.to_owned(), r.to_owned()];
        if !self.groups.contains_key(&k) {
            self.order.push(k.clone());
        }
        self.groups.entry(k).or_default()
    }
    fn num(&mut self, s: &str) -> f64 {
        if let Ok(v) = s.parse::<f64>()
            && v.is_finite()
        {
            return v;
        }
        self.builder.error = Some(Error::InvalidDecimal);
        0.
    }
    /// Write tax groups and totals and finish the document.
    pub fn xml(mut self) -> Result<String, Error> {
        let (mut lines, mut charges, mut discounts, mut tax) = (0., 0., 0., 0.);
        for k in &self.order {
            let v = self.groups.get(k).ok_or(Error::InvalidDecimal)?;
            let basis = v.lines + v.charges - v.discounts;
            let rate = k[2].parse::<f64>().map_err(|_| Error::InvalidDecimal)?;
            let amount = (basis * rate).round() / 100.;
            self.builder.apply(
                "addDocumentTax",
                &[
                    &k[0],
                    &k[1],
                    &money(basis),
                    &money(amount),
                    percent(&k[0], &k[2]),
                    &v.reason,
                    &v.code,
                    &money(v.lines),
                    &money(v.charges - v.discounts),
                ],
            );
            lines += v.lines;
            charges += v.charges;
            discounts += v.discounts;
            tax += amount;
        }
        let basis = lines + charges - discounts;
        self.builder.apply(
            "setDocumentSummation",
            &[
                &money(basis + tax),
                &money(basis + tax - self.prepaid),
                &money(lines),
                &money(charges),
                &money(discounts),
                &money(basis),
                &money(tax),
                "0",
                &money(self.prepaid),
            ],
        );
        self.builder.xml()
    }
    /// Equivalent of doCreateInvoice. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn create_invoice(
        &mut self,
        invoice_no: &str,
        invoice_date: &str,
        currency: &str,
        invoice_no_reference: &str,
    ) -> &mut Self {
        let invoice_no_reference = if invoice_no_reference.is_empty() {
            invoice_no
        } else {
            invoice_no_reference
        };
        self.builder.apply(
            "setDocumentInformation",
            &[invoice_no, "380", invoice_date, currency],
        );
        self.builder.apply(
            "setDocumentGeneralPaymentInformation",
            &["", invoice_no_reference],
        );
        self
    }
    /// Equivalent of doCreateCreditMemo. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn create_credit_memo(
        &mut self,
        credit_memo_no: &str,
        invoice_date: &str,
        currency: &str,
        credit_memo_no_reference: &str,
    ) -> &mut Self {
        let credit_memo_no_reference = if credit_memo_no_reference.is_empty() {
            credit_memo_no
        } else {
            credit_memo_no_reference
        };
        self.builder.apply(
            "setDocumentInformation",
            &[credit_memo_no, "381", invoice_date, currency],
        );
        self.builder.apply(
            "setDocumentGeneralPaymentInformation",
            &["", credit_memo_no_reference],
        );
        self
    }
    /// Equivalent of doSetPaymentTerms. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_payment_terms(&mut self, description: &str, due_date: &str) -> &mut Self {
        self.builder
            .apply("addDocumentPaymentTerm", &[description, due_date]);
        self
    }
    /// Equivalent of doSetPaymentMeansForDebitTransfer. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_payment_means_for_debit_transfer(&mut self, is_sepa: bool, buyer_iban: &str) -> &mut Self {
        let code = if is_sepa { "59" } else { "31" };
        self.builder
            .apply("addDocumentPaymentMean", &[code, "", "", "", "", buyer_iban]);
        self
    }
    /// Equivalent of doSetPaymentMeansForCreditTransfer. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_payment_means_for_credit_transfer(
        &mut self,
        is_sepa: bool,
        payee_iban: &str,
        payee_account_name: &str,
        payee_prop_id: &str,
        payee_bic: &str,
    ) -> &mut Self {
        let code = if is_sepa { "58" } else { "30" };
        self.builder.apply(
            "addDocumentPaymentMean",
            &[
                code,
                "",
                "",
                "",
                "",
                "",
                payee_iban,
                payee_account_name,
                payee_prop_id,
                payee_bic,
            ],
        );
        self
    }
    /// Equivalent of doSetPaymentMeansForBankCard. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_payment_means_for_bank_card(
        &mut self,
        card_type: &str,
        card_id: &str,
        card_holder_name: &str,
    ) -> &mut Self {
        self.builder.apply(
            "addDocumentPaymentMean",
            &["48", "", card_type, card_id, card_holder_name],
        );
        self
    }
    /// Equivalent of doSetPaymentMeansForCreditCard. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_payment_means_for_credit_card(
        &mut self,
        card_type: &str,
        card_id: &str,
        card_holder_name: &str,
    ) -> &mut Self {
        self.builder.apply(
            "addDocumentPaymentMean",
            &["54", "", card_type, card_id, card_holder_name],
        );
        self
    }
    /// Equivalent of doSetPaymentMeansForDebitCard. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_payment_means_for_debit_card(
        &mut self,
        card_type: &str,
        card_id: &str,
        card_holder_name: &str,
    ) -> &mut Self {
        self.builder.apply(
            "addDocumentPaymentMean",
            &["55", "", card_type, card_id, card_holder_name],
        );
        self
    }
    /// Equivalent of doAddNote. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn add_note(&mut self, note: &str, subject_code: &str, content_code: &str) -> &mut Self {
        self.builder
            .apply("addDocumentNote", &[note, content_code, subject_code]);
        self
    }
    /// Equivalent of doSetBuyerOrderReferenceDocument. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_buyer_order_reference_document(&mut self, order_no: &str, order_date: &str) -> &mut Self {
        self.builder
            .apply("setDocumentBuyerOrderReferencedDocument", &[order_no, order_date]);
        self
    }
    /// Equivalent of doAddAdditionalReferencedDocument. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn add_additional_referenced_document(
        &mut self,
        issuer_assigned_id: &str,
        issue_date_time: &str,
        type_code: &str,
        name: &str,
        reference_type_code: &str,
        filename: &str,
        base64: &str,
    ) -> &mut Self {
        self.builder.apply(
            "addDocumentAdditionalReferencedDocument",
            &[
                issuer_assigned_id,
                type_code,
                "",
                name,
                reference_type_code,
                issue_date_time,
                filename,
                base64,
            ],
        );
        self
    }
    /// Equivalent of doSetDeliveryNoteReferenceDocument. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_delivery_note_reference_document(
        &mut self,
        delivery_note_no: &str,
        delivery_note_date: &str,
    ) -> &mut Self {
        self.builder.apply(
            "setDocumentDeliveryNoteReferencedDocument",
            &[delivery_note_no, delivery_note_date],
        );
        self
    }
    /// Equivalent of doSetInvoiceReferencedDocument. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_invoice_referenced_document(&mut self, id: &str, issue_date_time: &str) -> &mut Self {
        self.builder
            .apply("setDocumentInvoiceReferencedDocument", &[id, "", issue_date_time]);
        self
    }
    /// Equivalent of doSetSpecifiedProcuringProject. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_specified_procuring_project(&mut self, id: &str, name: &str) -> &mut Self {
        self.builder.apply("setDocumentProcuringProject", &[id, name]);
        self
    }
    /// Equivalent of doSetSupplyChainEvent. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_supply_chain_event(&mut self, date: &str) -> &mut Self {
        self.builder.apply("setDocumentSupplyChainEvent", &[date]);
        self
    }
    /// Equivalent of doSetBuyer. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_buyer(
        &mut self,
        name: &str,
        postcode: &str,
        city: &str,
        street: &str,
        country: &str,
        buyer_reference: &str,
        id: &str,
        global_id: &str,
        global_idscheme: &str,
    ) -> &mut Self {
        self.builder.apply("setDocumentBuyer", &[name, id]);
        self.builder.apply(
            "setDocumentBuyerAddress",
            &[street, "", "", postcode, city, country],
        );
        self.builder
            .apply("addDocumentBuyerGlobalId", &[global_id, global_idscheme]);
        self.builder
            .apply("setDocumentBuyerReference", &[buyer_reference]);
        self
    }
    /// Equivalent of doSetBuyerContact. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_buyer_contact(
        &mut self,
        name: &str,
        orgunit: &str,
        email_address: &str,
        phoneno: &str,
        faxno: &str,
    ) -> &mut Self {
        self.builder.apply(
            "setDocumentBuyerContact",
            &[name, orgunit, phoneno, faxno, email_address],
        );
        self
    }
    /// Equivalent of doAddBuyerTaxRegistration. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn add_buyer_tax_registration(&mut self, no: &str, scheme_id: &str) -> &mut Self {
        self.builder
            .apply("addDocumentBuyerTaxRegistration", &[no, scheme_id]);
        self
    }
    /// Equivalent of doSetBuyerElectronicCommunication. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_buyer_electronic_communication(&mut self, uri: &str, uri_scheme: &str) -> &mut Self {
        let uri_scheme = if uri_scheme.is_empty() { "EM" } else { uri_scheme };
        self.builder
            .apply("setDocumentBuyerCommunication", &[uri_scheme, uri]);
        self
    }
    /// Equivalent of doSetSeller. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_seller(
        &mut self,
        name: &str,
        postcode: &str,
        city: &str,
        street: &str,
        country: &str,
        id: &str,
        global_id: &str,
        global_idscheme: &str,
    ) -> &mut Self {
        self.builder.apply("setDocumentSeller", &[name, id]);
        self.builder.apply(
            "setDocumentSellerAddress",
            &[street, "", "", postcode, city, country],
        );
        self.builder
            .apply("addDocumentSellerGlobalId", &[global_id, global_idscheme]);
        self
    }
    /// Equivalent of doSetSellerContact. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_seller_contact(
        &mut self,
        name: &str,
        orgunit: &str,
        email_address: &str,
        phoneno: &str,
        faxno: &str,
    ) -> &mut Self {
        self.builder.apply(
            "setDocumentSellerContact",
            &[name, orgunit, phoneno, faxno, email_address],
        );
        self
    }
    /// Equivalent of doAddSellerTaxRegistration. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn add_seller_tax_registration(&mut self, no: &str, scheme_id: &str) -> &mut Self {
        self.builder
            .apply("addDocumentSellerTaxRegistration", &[no, scheme_id]);
        self
    }
    /// Equivalent of doSetSellerElectronicCommunication. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_seller_electronic_communication(&mut self, uri: &str, uri_scheme: &str) -> &mut Self {
        let uri_scheme = if uri_scheme.is_empty() { "EM" } else { uri_scheme };
        self.builder
            .apply("setDocumentSellerCommunication", &[uri_scheme, uri]);
        self
    }
    /// Equivalent of doAddTradeLineCommentItem. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn add_trade_line_comment_item(&mut self, line_id: &str, comment: &str) -> &mut Self {
        self.builder.apply("addNewTextPosition", &[line_id]);
        self.builder.apply("setDocumentPositionNote", &[comment]);
        self
    }
    /// Equivalent of doAddTradeLineItem. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn add_trade_line_item(
        &mut self,
        line_id: &str,
        product_name: &str,
        unit_price: &str,
        quantity: &str,
        unit_code: &str,
        allowance_charge_amount: &str,
        allowance_charge_reason: &str,
        tax_category_code: &str,
        tax_type_code: &str,
        tax_percent: &str,
    ) -> &mut Self {
        let adj = self.num(allowance_charge_amount);
        let total = ((self.num(unit_price) * self.num(quantity) + adj) * 100.).round() / 100.;
        self.builder.apply("addNewPosition", &[line_id]);
        self.builder
            .apply("setDocumentPositionProductDetails", &[product_name]);
        self.builder.apply("setDocumentPositionNetPrice", &[unit_price]);
        self.builder
            .apply("setDocumentPositionQuantity", &[quantity, unit_code]);
        self.builder.apply(
            "addDocumentPositionTax",
            &[
                tax_category_code,
                tax_type_code,
                percent(tax_category_code, tax_percent),
            ],
        );
        self.builder
            .apply("setDocumentPositionLineSummation", &[&money(total)]);
        if adj != 0. {
            self.builder.apply(
                "addDocumentPositionAllowanceCharge",
                &[
                    &money(adj.abs()),
                    if adj > 0. { "true" } else { "false" },
                    "",
                    "",
                    "",
                    allowance_charge_reason,
                ],
            );
        }
        self.group(tax_category_code, tax_type_code, tax_percent).lines += total;
        self
    }
    /// Equivalent of doSetDocumentPositionNote. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_document_position_note(&mut self, content: &str) -> &mut Self {
        self.builder.apply("setDocumentPositionNote", &[content]);
        self
    }
    /// Equivalent of doAddTradeLineItemWithSurcharge. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn add_trade_line_item_with_surcharge(
        &mut self,
        line_id: &str,
        product_name: &str,
        unit_price: &str,
        charge_amount: &str,
        charge_reason: &str,
        quantity: &str,
        unit_code: &str,
        tax_category_code: &str,
        tax_type_code: &str,
        tax_percent: &str,
    ) -> &mut Self {
        let adj = self.num(charge_amount).abs();
        let total = ((self.num(unit_price) * self.num(quantity) + adj) * 100.).round() / 100.;
        self.builder.apply("addNewPosition", &[line_id]);
        self.builder
            .apply("setDocumentPositionProductDetails", &[product_name]);
        self.builder.apply("setDocumentPositionNetPrice", &[unit_price]);
        self.builder
            .apply("setDocumentPositionQuantity", &[quantity, unit_code]);
        self.builder.apply(
            "addDocumentPositionTax",
            &[
                tax_category_code,
                tax_type_code,
                percent(tax_category_code, tax_percent),
            ],
        );
        self.builder
            .apply("setDocumentPositionLineSummation", &[&money(total)]);
        if adj != 0. {
            self.builder.apply(
                "addDocumentPositionAllowanceCharge",
                &[
                    &money(adj.abs()),
                    if adj > 0. { "true" } else { "false" },
                    "",
                    "",
                    "",
                    charge_reason,
                ],
            );
        }
        self.group(tax_category_code, tax_type_code, tax_percent).lines += total;
        self
    }
    /// Equivalent of doAddTradeLineItemWithDiscount. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn add_trade_line_item_with_discount(
        &mut self,
        line_id: &str,
        product_name: &str,
        unit_price: &str,
        discount_amount: &str,
        discount_reason: &str,
        quantity: &str,
        unit_code: &str,
        tax_category_code: &str,
        tax_type_code: &str,
        tax_percent: &str,
    ) -> &mut Self {
        let adj = -self.num(discount_amount).abs();
        let total = ((self.num(unit_price) * self.num(quantity) + adj) * 100.).round() / 100.;
        self.builder.apply("addNewPosition", &[line_id]);
        self.builder
            .apply("setDocumentPositionProductDetails", &[product_name]);
        self.builder.apply("setDocumentPositionNetPrice", &[unit_price]);
        self.builder
            .apply("setDocumentPositionQuantity", &[quantity, unit_code]);
        self.builder.apply(
            "addDocumentPositionTax",
            &[
                tax_category_code,
                tax_type_code,
                percent(tax_category_code, tax_percent),
            ],
        );
        self.builder
            .apply("setDocumentPositionLineSummation", &[&money(total)]);
        if adj != 0. {
            self.builder.apply(
                "addDocumentPositionAllowanceCharge",
                &[
                    &money(adj.abs()),
                    if adj > 0. { "true" } else { "false" },
                    "",
                    "",
                    "",
                    discount_reason,
                ],
            );
        }
        self.group(tax_category_code, tax_type_code, tax_percent).lines += total;
        self
    }
    /// Equivalent of doAddLogisticsServiceCharge. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn add_logistics_service_charge(
        &mut self,
        amount: &str,
        description: &str,
        tax_type_code: &str,
        tax_category_code: &str,
        tax_percent: &str,
    ) -> &mut Self {
        let v = self.num(amount);
        self.builder.add_document_logistics_service_charge(
            description,
            amount,
            &[super::LogisticsTax {
                type_code: tax_type_code,
                category_code: tax_category_code,
                rate: tax_percent,
            }],
        );
        self.group(tax_category_code, tax_type_code, tax_percent).charges += v;
        self
    }
    /// Equivalent of doAddTradeAllowanceCharge. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn add_trade_allowance_charge(
        &mut self,
        actual_amount: &str,
        reason: &str,
        tax_category_code: &str,
        tax_type_code: &str,
        tax_percent: &str,
    ) -> &mut Self {
        let v = self.num(actual_amount);
        if v != 0. {
            self.builder.apply(
                "addDocumentAllowanceCharge",
                &[
                    &money(v.abs()),
                    if v > 0. { "true" } else { "false" },
                    tax_category_code,
                    tax_type_code,
                    tax_percent,
                    "",
                    "",
                    "",
                    "",
                    "",
                    "",
                    reason,
                ],
            );
            let t = self.group(tax_category_code, tax_type_code, tax_percent);
            if v > 0. { t.charges += v } else { t.discounts -= v }
        }
        self
    }
    /// Equivalent of doAddApplicableTradeTax. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn add_applicable_trade_tax(
        &mut self,
        basis_amount: &str,
        percent: &str,
        category_code: &str,
        type_code: &str,
        allowance_charge_basis_amount: &str,
        exemption_reason_code: &str,
        exemption_reason: &str,
    ) -> &mut Self {
        let b = self.num(basis_amount);
        let v = self.num(percent);
        let type_code = if type_code.is_empty() { "VAT" } else { type_code };
        let amount = &money(b * v / 100.);
        let rate = percent;
        self.builder.apply(
            "addDocumentTax",
            &[
                category_code,
                type_code,
                basis_amount,
                amount,
                rate,
                exemption_reason,
                exemption_reason_code,
                "",
                allowance_charge_basis_amount,
            ],
        );
        self
    }
    /// Equivalent of doAddApplicableTradeTax2. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn add_applicable_trade_tax2(
        &mut self,
        basis_amount: &str,
        calculated_amount: &str,
        category_code: &str,
        type_code: &str,
        allowance_charge_basis_amount: &str,
        exemption_reason_code: &str,
        exemption_reason: &str,
    ) -> &mut Self {
        let b = self.num(basis_amount);
        let v = self.num(calculated_amount);
        let type_code = if type_code.is_empty() { "VAT" } else { type_code };
        let amount = calculated_amount;
        let rate = &money(v * 100. / b);
        self.builder.apply(
            "addDocumentTax",
            &[
                category_code,
                type_code,
                basis_amount,
                amount,
                rate,
                exemption_reason,
                exemption_reason_code,
                "",
                allowance_charge_basis_amount,
            ],
        );
        self
    }
    /// Equivalent of doSetVatExemptionReason. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_vat_exemption_reason(
        &mut self,
        tax_category_code: &str,
        tax_type_code: &str,
        tax_percent: &str,
        tax_exemption_reason_code: &str,
        tax_exemption_reason: &str,
    ) -> &mut Self {
        let v = self.group(tax_category_code, tax_type_code, tax_percent);
        v.reason = tax_exemption_reason.into();
        v.code = tax_exemption_reason_code.into();
        self
    }
    /// Equivalent of doSetPrepaidAmount. Empty strings omit optional arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn set_prepaid_amount(&mut self, total_prepaid_amount: &str) -> &mut Self {
        self.prepaid = self.num(total_prepaid_amount);
        self
    }
}
