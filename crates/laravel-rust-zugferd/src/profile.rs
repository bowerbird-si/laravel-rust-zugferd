//! Guideline identifiers recognized by PHP ZugferdProfileResolver.

/// Invoice profile, including the version for XRechnung.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[repr(u8)]
pub enum Profile {
    /// The Basic guideline.
    Basic = 0,
    /// The BasicWL guideline.
    BasicWL = 1,
    /// The EN16931 guideline.
    EN16931 = 2,
    /// The Extended guideline.
    Extended = 3,
    /// The XRechnung12 guideline.
    XRechnung12 = 4,
    /// The XRechnung20 guideline.
    XRechnung20 = 5,
    /// The XRechnung21 guideline.
    XRechnung21 = 6,
    /// The XRechnung22 guideline.
    XRechnung22 = 7,
    /// The Minimum guideline.
    Minimum = 8,
    /// The XRechnung23 guideline.
    XRechnung23 = 9,
    /// The XRechnung30 guideline.
    XRechnung30 = 10,
}
impl Profile {
    /// Canonical guideline ID for writing the document context.
    pub fn guideline(self) -> &'static str {
        match self {
            Self::Basic => "urn:cen.eu:en16931:2017#compliant#urn:factur-x.eu:1p0:basic",
            Self::BasicWL => "urn:factur-x.eu:1p0:basicwl",
            Self::EN16931 => "urn:cen.eu:en16931:2017",
            Self::Extended => "urn:cen.eu:en16931:2017#conformant#urn:factur-x.eu:1p0:extended",
            Self::XRechnung12 => "urn:cen.eu:en16931:2017#compliant#urn:xoev-de:kosit:standard:xrechnung_1.2",
            Self::XRechnung20 => "urn:cen.eu:en16931:2017#compliant#urn:xoev-de:kosit:standard:xrechnung_2.0",
            Self::XRechnung21 => "urn:cen.eu:en16931:2017#compliant#urn:xoev-de:kosit:standard:xrechnung_2.1",
            Self::XRechnung22 => "urn:cen.eu:en16931:2017#compliant#urn:xoev-de:kosit:standard:xrechnung_2.2",
            Self::Minimum => "urn:factur-x.eu:1p0:minimum",
            Self::XRechnung23 => "urn:cen.eu:en16931:2017#compliant#urn:xoev-de:kosit:standard:xrechnung_2.3",
            Self::XRechnung30 => "urn:cen.eu:en16931:2017#compliant#urn:xeinkauf.de:kosit:xrechnung_3.0",
        }
    }
    /// Resolve a guideline, including the historical ZUGFeRD aliases.
    pub fn parse(id: &str) -> Option<Self> {
        match id {
            "urn:cen.eu:en16931:2017#compliant#urn:factur-x.eu:1p0:basic"
            | "urn:cen.eu:en16931:2017#compliant#urn:zugferd.de:2p0:basic" => Some(Self::Basic),
            "urn:factur-x.eu:1p0:basicwl" | "urn:zugferd.de:2p0:basicwl" => Some(Self::BasicWL),
            "urn:cen.eu:en16931:2017" => Some(Self::EN16931),
            "urn:cen.eu:en16931:2017#conformant#urn:factur-x.eu:1p0:extended"
            | "urn:cen.eu:en16931:2017#conformant#urn:zugferd.de:2p0:extended" => Some(Self::Extended),
            "urn:cen.eu:en16931:2017#compliant#urn:xoev-de:kosit:standard:xrechnung_1.2" => {
                Some(Self::XRechnung12)
            }
            "urn:cen.eu:en16931:2017#compliant#urn:xoev-de:kosit:standard:xrechnung_2.0" => {
                Some(Self::XRechnung20)
            }
            "urn:cen.eu:en16931:2017#compliant#urn:xoev-de:kosit:standard:xrechnung_2.1" => {
                Some(Self::XRechnung21)
            }
            "urn:cen.eu:en16931:2017#compliant#urn:xoev-de:kosit:standard:xrechnung_2.2" => {
                Some(Self::XRechnung22)
            }
            "urn:factur-x.eu:1p0:minimum" | "urn:zugferd.de:2p0:minimum" => Some(Self::Minimum),
            "urn:cen.eu:en16931:2017#compliant#urn:xoev-de:kosit:standard:xrechnung_2.3" => {
                Some(Self::XRechnung23)
            }
            "urn:cen.eu:en16931:2017#compliant#urn:xeinkauf.de:kosit:xrechnung_3.0" => {
                Some(Self::XRechnung30)
            }
            _ => None,
        }
    }
}

impl Profile {
    /// Return the attachment filename, XMP level and version.
    pub fn pdf_definition(self) -> (&'static str, &'static str, &'static str) {
        crate::pdf::info(self)
    }
}
