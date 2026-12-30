# Getting started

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
is EN 16931. Set `ZUGFERD_MAX_BYTES` to tighten the upload limit.
