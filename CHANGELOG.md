# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.1.0] - 2026-12-30

### Added

- Build and read ZUGFeRD 2.x and Factur-X invoices as Cross Industry Invoice XML, in every profile from Minimum to
  Extended and XRechnung.
- `QuickDescriptor` for invoices with line totals, VAT groups and document totals in exact decimals.
- Embed an invoice and other files in a PDF/A-3 file, and read them back.
- Check required fields, pass the XML to an external validator, convert between profiles and export JSON.
- A Laravel service with limits for XML and PDF uploads.
