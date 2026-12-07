use gha_lint::{DiagnosticLevel, run_analysis};
use std::path::PathBuf;

#[test]
fn github_actions_workflows_pass_lint() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workflows_dir = manifest_dir.join(".github/workflows");

    let diagnostics = run_analysis(&workflows_dir).expect("gha_lint analysis failed");

    let errors: Vec<_> = diagnostics
        .into_iter()
        .filter(|d| matches!(d.level, DiagnosticLevel::Error))
        .collect();

    assert!(
        errors.is_empty(),
        "GitHub Actions workflow lint errors:\n{errors:#?}"
    );
}
