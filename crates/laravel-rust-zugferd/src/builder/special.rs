use super::{Builder, DEFAULT_MAX_XML_BYTES, Error, format_decimal, too_large};
use base64::{Engine, engine::general_purpose::STANDARD};

pub(super) fn attachment_type(name: &str, args: &[&str]) -> Result<&'static str, Error> {
    let (filename, encoded) = match name {
        "addDocumentAdditionalReferencedDocument" => (args[6], args[7]),
        "addDocumentInvoiceSupportingDocumentWithBase64Data" => (args[1], args[2]),
        _ => return Ok(""),
    };
    if filename.is_empty() && encoded.is_empty() {
        return Ok("");
    }
    if filename.contains(['/', '\\']) || encoded.is_empty() || STANDARD.decode(encoded).is_err() {
        return Err(Error::InvalidField("base64 attachment"));
    }
    let (_, ext) = filename
        .rsplit_once('.')
        .ok_or(Error::InvalidField("attachment filename"))?;
    match ext.to_ascii_lowercase().as_str() {
        "pdf" => Ok("application/pdf"),
        "csv" => Ok("text/csv"),
        "jpg" | "jpeg" => Ok("image/jpeg"),
        "png" => Ok("image/png"),
        "xlsx" => Ok("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        "ods" => Ok("application/vnd.oasis.opendocument.spreadsheet"),
        _ => Err(Error::InvalidField("attachment extension")),
    }
}

/// One early payment discount in addDocumentPaymentTermXRechnung.
#[derive(Clone, Copy, Default)]
pub struct Discount<'a> {
    /// Payment period in days.
    pub days: u32,
    /// Discount percentage.
    pub percent: &'a str,
    /// Optional calculation basis.
    pub basis: &'a str,
}
/// A tax in addDocumentLogisticsServiceCharge.
#[derive(Clone, Copy, Default)]
pub struct LogisticsTax<'a> {
    /// Tax type code.
    pub type_code: &'a str,
    /// Tax category.
    pub category_code: &'a str,
    /// Decimal percentage.
    pub rate: &'a str,
}
impl Builder {
    /// Add a supporting document from caller-supplied bytes, as in addDocumentInvoiceSupportingDocumentWithFile.
    pub fn add_document_invoice_supporting_document_with_file(
        &mut self,
        id: &str,
        filename: &str,
        name: &str,
        data: &[u8],
    ) -> &mut Self {
        if self.error.is_some() {
            return self;
        }
        if data.len() > DEFAULT_MAX_XML_BYTES {
            self.error = Some(too_large());
            return self;
        }
        self.apply(
            "addDocumentInvoiceSupportingDocumentWithBase64Data",
            &[id, filename, &STANDARD.encode(data), name],
        )
    }
    /// Add the discount lines of addDocumentPaymentTermXRechnung.
    pub fn add_document_payment_term_xrechnung(
        &mut self,
        description: &str,
        due_date: &str,
        mandate: &str,
        discounts: &[Discount<'_>],
    ) -> &mut Self {
        if description.is_empty() || self.error.is_some() {
            return self;
        }
        let mut text = String::new();
        for discount in discounts {
            let Ok(percent) = format_decimal(discount.percent) else {
                self.error = Some(Error::InvalidDecimal);
                return self;
            };
            text.push_str(&format!("#SKONTO#TAGE={}#PROZENT={percent}#", discount.days));
            if !discount.basis.is_empty() {
                let Ok(basis) = format_decimal(discount.basis) else {
                    self.error = Some(Error::InvalidDecimal);
                    return self;
                };
                text.push_str(&format!("BASISBETRAG={basis}#"));
            }
            text.push('\n');
            if text.len() > DEFAULT_MAX_XML_BYTES {
                self.error = Some(too_large());
                return self;
            }
        }
        if description.len() > DEFAULT_MAX_XML_BYTES {
            self.error = Some(too_large());
            return self;
        }
        text.push_str(description);
        self.apply(
            "addDocumentPaymentTerm",
            &[
                text.trim_matches([' ', '\t', '\n', '\r', '\0', '\u{b}']),
                due_date,
                mandate,
            ],
        )
    }
    /// Add the shipping charge and taxes of addDocumentLogisticsServiceCharge.
    pub fn add_document_logistics_service_charge(
        &mut self,
        description: &str,
        amount: &str,
        taxes: &[LogisticsTax<'_>],
    ) -> &mut Self {
        self.apply("addDocumentLogisticsServiceCharge", &[description, amount]);
        if self.mask == 16 {
            for tax in taxes {
                if self.error.is_some() {
                    break;
                }
                self.apply("logisticsTax", &[tax.type_code, tax.category_code, tax.rate]);
            }
        }
        self
    }
}
