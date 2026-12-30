//! Register a configured invoice service with Laravel.
use crate::{Builder, DEFAULT_MAX_XML_BYTES, Document, Error, Profile, ReaderLimits};
use laravel::config::{Config as LaravelConfig, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

/// Defaults used when building and reading invoices.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// Guideline selected by the application.
    pub profile: Profile,
    /// Upper bound for an XML upload.
    pub max_bytes: usize,
    /// PDF input limit (default 32 MiB, maximum 64 MiB).
    pub max_pdf_bytes: usize,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            profile: Profile::EN16931,
            max_bytes: DEFAULT_MAX_XML_BYTES,
            max_pdf_bytes: 32 << 20,
        }
    }
}

/// XML methods of the PHP ZugferdLaravel facade.
#[derive(Clone, Copy, Default)]
pub struct Service(pub Config);
impl Service {
    /// Start a new builder using the application's profile.
    pub fn builder(&self) -> Builder {
        Builder::new(self.0.profile)
    }
    /// Detect the profile and parse a document as in readXmlFromString.
    pub fn read_xml(&self, input: &str) -> Result<Document, Error> {
        let limit = self.limit();
        Document::read_with_limits(input, ReaderLimits::new().with_max_xml_bytes(limit))
    }
}

/// Laravel provider for the XML builder and reader.
///
/// ```
/// use laravel_rust_zugferd::adapter::Provider;
/// let _app=laravel::Application::configure().with_providers(|providers| {
///     providers.add(Provider);
/// });
/// ```
#[derive(Default, Clone, Copy)]
pub struct Provider;
impl ServiceProvider for Provider {
    fn config(&self, config: &mut LaravelConfig, env: &Env) {
        let mut defaults = Config::default();
        if let Some(size) = env.get::<usize>("ZUGFERD_MAX_BYTES") {
            defaults.max_bytes = size
        }
        if let Some(size) = env.get::<usize>("ZUGFERD_MAX_PDF_BYTES") {
            defaults.max_pdf_bytes = size;
        }
        config.set(defaults);
    }
    fn register(&self, app: &mut Registrar) {
        app.singleton(|app: Container| async move {
            let cfg = app.config().get::<Config>().copied().unwrap_or_default();
            Ok(Service(cfg))
        });
    }
}

impl Service {
    fn pdf_limit(&self) -> usize {
        match self.0.max_pdf_bytes {
            0 => 32 << 20,
            n => n.min(64 << 20),
        }
    }
    fn limit(&self) -> usize {
        match self.0.max_bytes {
            0 => DEFAULT_MAX_XML_BYTES,
            n => n.min(DEFAULT_MAX_XML_BYTES),
        }
    }
    /// Embed XML subject to this service's invoice limit.
    pub fn attach_pdf(
        &self,
        src: &[u8],
        xml: &str,
        options: crate::pdf::PdfOptions<'_>,
    ) -> crate::pdf::PdfResult<Vec<u8>> {
        if src.len() > self.pdf_limit() {
            return Err("PDF exceeds upload limit".into());
        }
        self.read_xml(xml)?.attach_pdf(src, options)
    }
    /// Read an invoice and its associated files.
    pub fn read_pdf(&self, src: &[u8]) -> crate::pdf::PdfResult<crate::pdf::InvoicePdf> {
        if src.len() > self.pdf_limit() {
            return Err("PDF exceeds upload limit".into());
        }
        let r = crate::pdf::read_pdf(src)?;
        if self.0.max_bytes > 0 && r.document.xml().len() > self.0.max_bytes {
            return Err("invoice exceeds service limit".into());
        }
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn service() -> Result<(), Error> {
        let service = Service::default();
        let xml = service.builder().xml()?;
        assert_eq!(service.read_xml(&xml)?.profile(), Profile::EN16931);
        assert_eq!(service.pdf_limit(), 32 << 20);
        let custom = Service(Config {
            max_bytes: 1,
            max_pdf_bytes: 48 << 20,
            ..Default::default()
        });
        assert_eq!(custom.pdf_limit(), 48 << 20);
        let small = Service(Config {
            max_bytes: 1,
            ..Default::default()
        });
        assert!(matches!(small.read_xml(&xml), Err(Error::LimitExceeded { .. })));
        Ok(())
    }
}
