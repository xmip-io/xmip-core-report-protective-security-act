use report::fixture::{Composed, LOCATIONS, held_to_its_words};
use report::{Regulations, State};

use crate::ProtectiveSecurityAct;

#[test]
fn it_names_each_requirement_once_cites_it_and_judges_nothing() {
    held_to_its_words(
        &Regulations::default()
            .with(Box::new(ProtectiveSecurityAct))
            .expect("held"),
    );
}

#[test]
fn each_requirement_is_cited_in_the_swedish_form() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&ProtectiveSecurityAct);
    assert!(
        probed.rows().all(|row| row.citation.contains(" kap. ")),
        "a chapter and section of the law, its förordning or PMFS 2022:1"
    );
}

#[test]
fn a_database_on_a_suppliers_server_is_a_gap_the_agreement_closes_outside() {
    let composed = Composed::of(LOCATIONS).kept("runtime", report::AtRest::Server("postgresql"));
    let probed = composed.probed_with(&ProtectiveSecurityAct);
    for name in ["Where what Xmip keeps is kept", "Who holds the keys"] {
        let found = &probed.requirement(name).expect("asked").finding;
        assert_eq!(found.state(), State::Gap, "{name}");
    }
    let agreement = &probed
        .requirement("Protective security agreement")
        .expect("asked")
        .finding;
    assert_eq!(agreement.state(), State::Gap);
}
