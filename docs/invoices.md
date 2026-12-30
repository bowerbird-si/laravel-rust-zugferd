# Building and reading invoices

## Choose a profile

The profile decides which fields reach the XML.

| Profile | Use it for |
| --- | --- |
| Minimum, Basic WL | Booking aids without invoice lines. In Germany these don't count as an invoice. |
| Basic | A simple invoice with lines |
| EN 16931 | The European standard. Start here unless your customer asks for another one. |
| Extended | Extra fields beyond the standard, agreed with the receiver |
| XRechnung | Invoices to German public bodies |

`Document::convert` moves an invoice to another profile. A smaller profile drops the fields that it doesn't have, so check the
result.

## Quick invoices

`QuickDescriptor` does the arithmetic. Give amounts as decimal text, such as `"75.00"`, with at most 12 digits before the
point and 6 after it.

- Each line is rounded to cents after its own discount or surcharge.
- VAT is grouped by category, type and rate. `19` and `19.00` are the same group.
- Call `set_prepaid_amount` before you ask for the XML.
- Call `set_vat_exemption_reason` after the first line with that VAT group.

Amounts are exact decimals, rounded half away from zero. PHP calculates with floating point, so it can differ by a
cent: 14.75 × 41.26 is 608.59 here and 608.58 in PHP.

## Detailed invoices

`Builder` gives access to every field of the format. It writes the amounts you supply and calculates nothing. Add a line
before its product, quantity and prices, and set a party before its address and contacts.

## Check an invoice

`Document::validate` lists the required fields that are missing for the profile. It doesn't check business rules, such as totals
that have to add up. Run an official validator for those: `validate_with` passes the profile and the XML to your own check.
Turn off network access in that validator.

## Read an invoice

```rust
use laravel_rust_zugferd::{Document, Error};

fn print(xml: &str) -> Result<(), Error> {
    let document = Document::read(xml)?;
    println!("{}", document.get_document_information().document_no);
    for line in document.lines() {
        println!("{}", line.get_document_position_product_details().name);
    }
    for tax in document.get_document_tax() {
        println!("{} {}", tax.category_code, tax.calculated_amount);
    }
    Ok(())
}
```

The reader detects the profile and keeps every value as text. A missing value is an empty string, so you can tell
it apart from `0.00`.

Treat an invoice from someone else as untrusted input. The reader refuses DTDs, external entities, XML over 10 MiB
and more than 200,000 attributes. A readable invoice can still be wrong or forged: check the seller, the bank account
and the totals before paying.
