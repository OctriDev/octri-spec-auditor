#![allow(clippy::unwrap_used)]
//! OpenAPI 3.1 and 3.2 let a requirement list role names for a scheme that has
//! no OAuth scopes. OpenAPI 3.0 requires an empty array there.
use octri_auditor::{AuditReport, AuditRequest, audit};
use serde_json::{Value, json};

fn report(version: &str, scheme: Value, requirement: Value) -> AuditReport {
    let mut value: Value =
        serde_json::from_str(include_str!("../../../fixtures/clean.json")).unwrap();
    value["openapi"] = json!(version);
    value["components"]["securitySchemes"] = json!({"credential":scheme});
    value["paths"]["/pets"]["get"]["security"] = json!([requirement]);
    let request: AuditRequest = serde_json::from_value(
        json!({"input":{"uri":"memory://audit/api.json","content":value.to_string()}}),
    )
    .unwrap();
    audit(&request).unwrap()
}
fn schemes() -> [Value; 2] {
    [
        json!({"type":"http","scheme":"bearer"}),
        json!({"type":"apiKey","in":"header","name":"X-Key"}),
    ]
}
fn codes(report: &AuditReport) -> Vec<&str> {
    report
        .findings
        .iter()
        .filter_map(|finding| finding.code.as_deref())
        .collect()
}

#[test]
fn role_names_are_accepted_where_the_specification_allows_them() {
    for version in ["3.1.0", "3.1.2", "3.2.0"] {
        for scheme in schemes() {
            let report = report(version, scheme, json!({"credential":["pets:read"]}));
            assert!(
                report.valid && report.complete,
                "{version}: {:?}",
                report.diagnostics
            );
            assert_eq!(report.score, 10.0, "{version}");
        }
    }
}

#[test]
fn openapi_30_still_requires_an_empty_array() {
    for version in ["3.0.0", "3.0.3", "3.0.4"] {
        for scheme in schemes() {
            let refused = report(version, scheme.clone(), json!({"credential":["pets:read"]}));
            assert!(!refused.valid, "{version}");
            assert_eq!(refused.score, 0.0, "{version}");
            assert_eq!(codes(&refused), ["INVALID_SECURITY_SCOPES"], "{version}");
            assert!(report(version, scheme, json!({"credential":[]})).valid);
        }
    }
}

#[test]
fn role_names_do_not_excuse_an_undefined_scheme() {
    let [scheme, _] = schemes();
    let report = report("3.1.2", scheme, json!({"missing":["pets:read"]}));
    assert!(!report.valid);
    assert_eq!(codes(&report), ["UNDEFINED_SECURITY_SCHEME"]);
}
