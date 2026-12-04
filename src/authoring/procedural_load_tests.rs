// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;

fn inputs() -> (Context, Source, String) {
    let context = Context::discover().expect("repository");
    let source = source(&context).expect("procedural-load source");
    let constitution = context.read(CONSTITUTION).expect("constitution");
    (context, source, constitution)
}

#[test]
fn every_effect_is_classified_and_every_class_is_used() {
    let (_, source, constitution) = inputs();
    let analysis = analyse(&source, &constitution).expect("the classification covers the source");
    for class in source.classes.keys() {
        assert!(
            analysis.classes.values().any(|(c, _, _)| c == class),
            "no effect is classified {class}; a class nobody uses is not a finding"
        );
    }
}

#[test]
fn an_unclassified_record_kind_fails() {
    let (_, mut source, constitution) = inputs();
    let at = source
        .effects
        .iter()
        .position(|e| e.head == "complete")
        .expect("a record kind");
    let removed = source.effects.remove(at);
    let error = analyse(&source, &constitution)
        .err()
        .expect("a record kind nobody classified must fail");
    assert!(
        error.to_string().contains(&removed.key),
        "the failure names the record: {error}"
    );
}

#[test]
fn a_classification_naming_no_effect_fails() {
    let (_, mut source, constitution) = inputs();
    let mut stale = source.effects[0].clone();
    stale.key = String::from("NoSuchRecordKind");
    source.effects.push(stale);
    assert!(
        analyse(&source, &constitution).is_err(),
        "a classification that names nothing in the constitution must fail"
    );
}

#[test]
fn a_role_with_no_function_fails() {
    let (_, mut source, constitution) = inputs();
    source.functions.retain(|(pattern, _)| pattern != "Source");
    assert!(
        analyse(&source, &constitution).is_err(),
        "an authority the table cannot name must fail rather than vanish"
    );
}

/// The measurement verifies that epistemic role separation eliminated identical
/// field-set echoing across source, evidence attester and independent reviewer
/// on `ReviewedReasonableAccommodation`, while still detecting repeated
/// attestation where legacy families carry it (e.g. ECONOMIC-CONSTITUTION).
#[test]
fn a_repeated_attestation_is_found_where_it_exists() {
    let (_, source, constitution) = inputs();
    let analysis = analyse(&source, &constitution).expect("analysis");
    let accommodation_key = (
        String::from("SUBSTANTIVE-EQUALITY-ORDINARY"),
        String::from("complete"),
        String::from("ReviewedReasonableAccommodation"),
    );
    let accommodation = &analysis.effects[&accommodation_key];
    assert_eq!(analysis.classes[&accommodation_key].0, "beneficial");
    assert!(
        accommodation.repeated.is_empty(),
        "epistemic role separation should leave no identical field-set echo on accommodation: {:?}",
        accommodation.repeated
    );
    assert!(
        analysis
            .effects
            .iter()
            .any(|((family, _, _), effect)| family == "ECONOMIC-CONSTITUTION"
                && !effect.repeated.is_empty()),
        "the detector must still report repeated attestation where legacy families carry it"
    );
}

#[test]
fn the_report_is_current() {
    let (context, source, constitution) = inputs();
    let analysis = analyse(&source, &constitution).expect("analysis");
    assert_eq!(
        context.read(REPORT).expect("report"),
        render(&source, &analysis).expect("render"),
        "procedural-load.md is stale; run ./generate.sh procedural-load"
    );
}
