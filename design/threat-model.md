# Invoice input

Treat XML, embedded data and attachment names as untrusted. Bound bytes before
parsing and count elements, attributes, namespace declarations and nesting as
the parser advances. Refuse DTDs and external entities. Do not fetch a schema,
dereference an invoice URI or use an attachment name as a filesystem path.

A profile identifier is a claim by the sender. Distinguish reading the document,
checking its fields and validating it against a specific external rule set.
An operational failure of an external validator must never mean success.

PDF processing requires separate limits for object count, reference traversal
and cumulative decompressed data. Do not infer PDF/A conformance from metadata.
