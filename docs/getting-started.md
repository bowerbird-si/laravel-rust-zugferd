# Getting started

## Turn an invoice PDF into Factur-X in Laravel

Enable the `laravel` feature, register `adapter::Provider` and resolve its service. Supply the invoice XML and a matching PDF/A source.

```rust
use laravel_rust_zugferd::{adapter::Service, pdf::PdfResult};

fn factur_x(service: &Service, pdf: &[u8], xml: &str) -> PdfResult<Vec<u8>> {
    service.attach_pdf(pdf, xml, Default::default())
}
```

Validate the result with veraPDF before distribution. Embedding the invoice
cannot repair missing fonts, colour spaces or other problems in the source.
Use a flat invoice PDF. The writer retains the original page tree and replaces
catalog metadata. Existing name trees and associated files are rejected.
The writer rejects forms, signature permissions and optional content by default.
Enabling `allow_catalog_loss` discards those catalog entries, invalidates signatures
and can change which layers are visible. Use an unencrypted, flat source.
The issue date must be a complete calendar date (format 102, YYYYMMDD).

QuickDescriptor rounds exact decimal amounts half away from zero. For
example, 14.75 × 41.26 gives 608.59 even when PHP gives 608.58.


This page shows how to add laravel-rust-zugferd to a project and where to go from there.

Add the crate:

```toml
[dependencies]
laravel-rust-zugferd = "0.1"
```

Then follow the quick start in the [README](https://github.com/bowerbird-si/laravel-rust-zugferd#quick-start).

## Choosing a profile

Choose Minimum, Basic WL, Basic, EN 16931, Extended or an XRechnung version
when creating the builder. A profile controls which fields reach the XML.
For example, Minimum omits invoice lines. The reader detects the guideline
from the document context.

Start a position before assigning its product, quantity, unit price, taxes
and line total. Add document taxes and supply the totals in the invoice
currency. The builder formats amounts and leaves the arithmetic to you.
Check the serialization result for errors before sending or storing XML.

## Reading an upload

Limit uploads before buffering them. The default XML limit is 10 MiB.
The reader rejects DTDs and external entities. An attachment filename is
metadata supplied by the sender. Choose your own destination if saving it.

Call `Document::read` and iterate over `lines()`, `taxes()`,
`allowances_and_charges()` and `payment_terms()`. Check `validate()` for
missing fields. Pass a closure to `validate_with` for official validation.

The callback receives the detected profile and original XML. Select the
appropriate local rules, disable network access in the validator and return
an error if validation fails or the tool cannot run. A successful parse
alone gives no guarantee that a recipient will accept an invoice.

## Reading products and taxes

Use the typed getters for values. For example, after reading the document
in the quick start, you can list product names and tax amounts separately.

```rust
for line in document.lines() {
    println!("{}", line.get_document_position_product_details().name);
}
for tax in document.get_document_tax() {
    println!("{} {}", tax.category_code, tax.calculated_amount);
}
```

A document with a header alone yields no products or taxes. A line with
a missing product name yields an empty string. Preserve the difference
between a missing amount and an explicit `0.00` when importing data.

## Laravel

Enable the `laravel` feature and register `adapter::Provider`. Resolve
`adapter::Service` and use `builder()` or `read_xml()`. The default profile
is EN 16931. Set `ZUGFERD_MAX_BYTES` to tighten the XML upload limit.

## Reading and writing hybrid invoices

Use `pdf::read_pdf` or `Service::read_pdf`. Inspect `document.xml()` and `files`. Configure `PdfOptions` when writing.
The reader recognizes factur-x.xml, xrechnung.xml, ZUGFeRD-invoice.xml
and zugferd-invoice.xml. The writer chooses Data for Minimum and Basic WL
and Alternative for the other profiles. Choose Source explicitly when the
PDF was rendered from the XML and the recipient requires that relationship.

The default conformance level is B. Templates support `%s`, `%%` and
`%1$s` through `%4$s` for invoice number, document kind, seller and date.
A nonempty metadata callback result takes priority. Additional files use
Supplement by default. Names are metadata. Never use them as paths or in a header.
Use `safe_name()` for an ASCII basename and encode download headers with the framework.
The writer requires a full date in format 102 (YYYYMMDD). Use `issue_date()`
to inspect the format. The service accepts PDF inputs up to 32 MiB by default.
Set `Config.max_pdf_bytes` or `ZUGFERD_MAX_PDF_BYTES` to raise the PDF limit to at most 64 MiB.
The separate 10 MiB XML limit also applies to the embedded invoice.
The reader accepts up to 200,000 XML attributes in total.

The core PDF reader accepts up to 64 MiB. The reader limits associated file traversal
to 256 visits and depth 12, with a combined attachment budget of 32 MiB.
The PDF parser also bounds object counts, nesting and decompression.

## Quick invoices and conversion

Use QuickDescriptor to group line totals, document adjustments and VAT.
Set the prepaid amount before finishing. Equivalent VAT rates such as
19 and 19.00 share a group. Set an exemption reason after adding its group.
Use at most 12 integer digits and six fractional digits for inputs.
Line amounts round to cents after applying the line adjustment. Settings apply to subsequent fields on a single builder.
Converting to a narrower profile discards unsupported fields and extensions.
Check required fields and business rules after conversion. JSON export
preserves the element order in a tree of names, attributes, text and children.
