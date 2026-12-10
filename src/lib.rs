#![forbid(unsafe_code)]
//! Säkerhetsskyddslagen (2018:585), Sweden's Protective Security Act, as
//! in force through SFS 2026:2142, with säkerhetsskyddsförordningen
//! (2021:955), through SFS 2026:2029, and Säkerhetspolisen's rules, PMFS
//! 2022:1, for those it supervises (ADR-0072, amendment 2026-12-09).
//! Försvarsmakten's rules, FFS 2025:3, for those it supervises, are read
//! with KSF, a module of its own.
//!
//! Whoever carries on security-sensitive activity analyzes its need of
//! protection (2 kap. 1 §) and protects the information that is security
//! classified against disclosure, change and destruction (2 kap. 2 §): an
//! information system handling it is assessed before it is put in
//! operation (3 kap. 1–3 §§ förordningen), traces what happens in it (3
//! kap. 4 §), and protects it with cryptography Försvarsmakten approved (3
//! kap. 5 §). Letting a supplier reach the activity, as by its running a
//! server, takes a special assessment, a suitability check and a protective
//! security agreement first (4 kap. 1, 3 and 7–8 §§).
//!
//! Each requirement is named in English and cited in the Swedish form.

use report::encryption_in_transit::EncryptionInTransit;
use report::{Regulation, Requirement};
use report_exposure::{Exposure, Reach};
use report_safeguard::{ApprovedCryptography, Audited, Duty, Identified, Roles};

/// Säkerhetsskyddslagen.
#[derive(Clone, Copy, Debug)]
pub struct ProtectiveSecurityAct;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Duty {
        name: "Protective security analysis",
        citation: "2 kap. 1 § säkerhetsskyddslagen (2018:585)",
        says: "Whether what Xmip carries is security-sensitive, and what protection it needs, is \
               the organization's protective security analysis, outside Xmip.",
        action: "Analyze, in the organization's protective security analysis, which of the \
                 information Xmip carries and keeps is security classified, and how it is \
                 protected.",
    },
    &Duty {
        name: "Assessed before operation",
        citation: "3 kap. 1–3 §§ säkerhetsskyddsförordningen (2021:955)",
        says: "Assessing the information system, Xmip a part of it, before it is put in \
               operation, and consulting Säkerhetspolisen or Försvarsmakten where the \
               förordning asks, is the organization's, outside Xmip.",
        action: "Make the special protective security assessment of the system, Xmip's nodes \
                 and Locations within it, and consult as 3 kap. asks, before the system is put \
                 in operation.",
    },
    &EncryptionInTransit {
        citation: "2 kap. 2 § säkerhetsskyddslagen (2018:585)",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "2 kap. 2 § säkerhetsskyddslagen (2018:585)",
    },
    &ApprovedCryptography {
        citation: "3 kap. 5 § säkerhetsskyddsförordningen (2021:955)",
        approves: "Försvarsmakten",
    },
    &Audited {
        name: "Traceability",
        citation: "3 kap. 4 § säkerhetsskyddsförordningen (2021:955); 4 kap. 25–29 §§ PMFS \
                   2022:1",
    },
    &Identified {
        citation: "4 kap. 7 § PMFS 2022:1",
    },
    &Roles {
        citation: "4 kap. 8 § PMFS 2022:1",
    },
    &Exposure {
        reach: Reach::Kept,
        citation: "4 kap. 1 och 7–8 §§ säkerhetsskyddslagen (2018:585)",
    },
    &Exposure {
        reach: Reach::Sent,
        citation: "4 kap. 1 och 7–8 §§ säkerhetsskyddslagen (2018:585)",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "2 kap. 2 § säkerhetsskyddslagen (2018:585)",
    },
    &Duty {
        name: "Protective security agreement",
        citation: "4 kap. 1 och 3 §§ säkerhetsskyddslagen (2018:585)",
        says: "Where a supplier may reach the security-sensitive activity — by running the \
               machines the nodes run on, a database server or a Location's far end — a \
               protective security agreement with it comes first, outside Xmip.",
        action: "Make a protective security agreement with each supplier that may reach the \
                 activity through Xmip, after the special assessment and suitability check \
                 4 kap. asks.",
    },
];

impl Regulation for ProtectiveSecurityAct {
    fn name(&self) -> &'static str {
        "Säkerhetsskyddslagen"
    }

    fn title(&self) -> &'static str {
        "Säkerhetsskyddslagen (2018:585), Sweden's Protective Security Act, with \
         säkerhetsskyddsförordningen (2021:955) and Säkerhetspolisen's PMFS 2022:1"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

#[cfg(test)]
mod tests;
