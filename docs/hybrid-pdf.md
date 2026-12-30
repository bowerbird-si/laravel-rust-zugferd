# Hybrid PDF invoices

A Factur-X or ZUGFeRD invoice is a PDF/A-3 file with the invoice XML attached.

## Prepare the PDF

Start from a flat, unencrypted PDF/A file that shows the same invoice. This package adds the XML and the PDF/A-3
description. It can't repair missing fonts or colour profiles.

These files are refused:

- PDFs that already have attachments
- forms, signed files and files with layers, unless you set `allow_catalog_loss`. That option removes those parts, which breaks a
  signature and can show hidden layers.

The invoice needs a full issue date (format 102, `YYYYMMDD`). `issue_date` shows the date and its format.

Check the result with [veraPDF](https://verapdf.org) before you send invoices to customers.

## Options

| Field of `PdfOptions` | Default | What it does |
| --- | --- | --- |
| `conformance` | `B` | PDF/A conformance level. `A` and `U` need a source that already meets them. |
| `relationship` | `Data` for Minimum and Basic WL, else `Alternative` | How the XML relates to the PDF. Set `Source` if the PDF was made from the XML and the receiver asks for it. |
| `extra` | none | More files to attach, such as a timesheet |
| `metadata` | none | A callback that sets the title, author, subject or keywords |

The title, author, subject and keywords are templates. `%1$s` is the invoice number, `%2$s` the document type, `%3$s`
the seller and `%4$s` the date.

## Read a hybrid invoice

```rust
use laravel_rust_zugferd::pdf::{PdfResult, read_pdf};

fn import(pdf: &[u8]) -> PdfResult<()> {
    let invoice = read_pdf(pdf)?;
    println!("{}", invoice.document.get_document_information().document_no);
    for file in &invoice.files {
        println!("{}: {} bytes", file.safe_name(), file.data.len());
    }
    Ok(())
}
```

The reader finds attachments called `factur-x.xml`, `xrechnung.xml`, `zugferd-invoice.xml` or `zugferd.xml`, in any
letter case. The other attachments are in the list of files.

A file name in a PDF is chosen by the sender. Never use it as a path. `safe_name` returns a plain ASCII name for a
download.

A PDF can be up to 64 MiB, and all attachments together up to 32 MiB. The Laravel service has its own lower limit,
see [Configuration](getting-started.md#configuration).
