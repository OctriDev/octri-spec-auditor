#![allow(clippy::unwrap_used)]
//! Webhooks and callbacks describe requests the API sends. They stay subject to
//! integrity and schema checks but are not operations a client can call.
use octri_auditor::{AuditReport, AuditRequest, audit, fixes};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn document() -> Value {
    serde_json::from_str(include_str!("../../../fixtures/clean.json")).unwrap()
}
fn request(value: &Value) -> AuditRequest {
    serde_json::from_value(
        json!({"input":{"uri":"memory://audit/api.json","content":value.to_string()}}),
    )
    .unwrap()
}
fn report(value: &Value) -> AuditReport {
    let report = audit(&request(value)).unwrap();
    assert!(report.valid && report.complete, "{:?}", report.diagnostics);
    report
}
/// A receiver with no operationId, tags, response schema, error contract or
/// request-body prose: every gap that used to cost points.
fn receiver() -> Value {
    json!({"post":{
        "requestBody":{"content":{"application/json":{"schema":{"type":"object","properties":{"id":{"type":"string"}}}}}},
        "responses":{"200":{"description":"Received"}}
    }})
}
fn denominator(report: &AuditReport, rule: &str) -> usize {
    report
        .by_rule
        .iter()
        .find(|result| result.rule_id == rule)
        .unwrap()
        .denominator
}

#[test]
fn webhooks_are_not_scored_as_operations() {
    for version in ["3.1.0", "3.1.2", "3.2.0"] {
        let mut value = document();
        value["openapi"] = json!(version);
        value["webhooks"] = json!({"petAdded":{"post":{"responses":{"200":{"description":"Received"}}}},"petRemoved":receiver()});
        let report = report(&value);
        assert_eq!(report.surface.operations, 1, "{version}");
        assert_eq!(report.score, 10.0, "{version}: {:?}", report.findings);
        assert!(
            report.findings.is_empty(),
            "{version}: {:?}",
            report.findings
        );
    }
}

#[test]
fn callbacks_are_not_scored_as_operations() {
    for version in ["3.0.4", "3.1.2", "3.2.0"] {
        let mut value = document();
        value["openapi"] = json!(version);
        value["paths"]["/pets"]["get"]["callbacks"] =
            json!({"done":{"{$request.query.callbackUrl}":receiver()}});
        let report = report(&value);
        assert_eq!(report.surface.operations, 1, "{version}");
        assert_eq!(report.score, 10.0, "{version}: {:?}", report.findings);
        assert!(
            report.findings.is_empty(),
            "{version}: {:?}",
            report.findings
        );
    }
}

#[test]
fn webhooks_do_not_dilute_a_gap_in_a_client_operation() {
    let mut value = document();
    value["paths"]["/pets"]["get"]["responses"]
        .as_object_mut()
        .unwrap()
        .remove("400");
    let without = report(&value);
    let mut receiver = document()["paths"]["/pets"]["get"].clone();
    receiver.as_object_mut().unwrap().remove("operationId");
    value["webhooks"] = (0..9)
        .map(|index| (format!("event{index}"), json!({"post":receiver})))
        .collect::<serde_json::Map<_, _>>()
        .into();
    let with = report(&value);
    assert_eq!(with.score, 9.0);
    assert_eq!(with.score, without.score);
    assert_eq!(denominator(&with, "error-responses"), 1);
}

#[test]
fn webhook_schemas_and_integrity_are_still_checked() {
    let mut value = document();
    value["webhooks"] = json!({"petAdded":receiver()});
    value["webhooks"]["petAdded"]["post"]["requestBody"]["content"]["application/json"]["schema"]
        ["properties"]["id"]["enum"] = json!([3]);
    let checked = report(&value);
    let finding = checked
        .findings
        .iter()
        .find(|finding| finding.rule_id == "schema-enum-domain")
        .unwrap();
    assert!(
        finding
            .location
            .address
            .pointer
            .starts_with("/webhooks/petAdded/")
    );

    let mut value = document();
    value["webhooks"] = json!({"petAdded":receiver()});
    value["webhooks"]["petAdded"]["post"]["operationId"] = json!("listPets");
    let duplicate = audit(&request(&value)).unwrap();
    assert!(!duplicate.valid);
    assert!(
        duplicate
            .findings
            .iter()
            .any(|finding| finding.code.as_deref() == Some("DUPLICATE_OPERATION_ID"))
    );
}

#[test]
fn proposed_names_still_avoid_webhook_operation_ids() {
    let mut value = document();
    value["paths"]["/pets"]["get"]["operationId"] = json!("get_user");
    value["paths"]["/other"] = value["paths"]["/pets"].clone();
    value["paths"]["/other"]["get"]["operationId"] = json!("get-user");
    // Whichever path is reported, its first free suffix belongs to a webhook.
    value["webhooks"] = json!({"petAdded":receiver(),"otherAdded":receiver()});
    value["webhooks"]["petAdded"]["post"]["operationId"] = json!("getPets_2");
    value["webhooks"]["otherAdded"]["post"]["operationId"] = json!("getOther_2");
    let before = report(&value);
    let finding = before
        .findings
        .iter()
        .find(|finding| finding.rule_id == "operation-id-unique")
        .unwrap();
    let proposed = finding.fix.as_ref().unwrap().after.clone().unwrap();
    assert!(proposed.as_str().unwrap().ends_with("_3"), "{proposed}");
    let fixed = fixes::apply(&fixes::FixRequest {
        request: request(&value),
        keys: vec![finding.key.clone()],
        expected_files: fixes::hashes(&before),
        inputs: BTreeMap::new(),
    })
    .unwrap();
    assert!(fixed.report.valid, "{:?}", fixed.report.diagnostics);
}

#[test]
fn a_webhook_server_is_not_the_client_base_url() {
    let mut value = document();
    value.as_object_mut().unwrap().remove("servers");
    value["webhooks"] = json!({"petAdded":receiver()});
    value["webhooks"]["petAdded"]["post"]["servers"] =
        json!([{"url":"https://receiver.example.com"}]);
    let report = report(&value);
    let rules: Vec<_> = report
        .findings
        .iter()
        .map(|finding| finding.rule_id.as_str())
        .collect();
    assert_eq!(rules, ["server-url"]);
}

#[test]
fn a_document_with_only_webhooks_has_no_client_operations() {
    let mut value = document();
    value.as_object_mut().unwrap().remove("paths");
    value["webhooks"] = json!({"petAdded":receiver()});
    assert_eq!(report(&value).surface.operations, 0);
}
