type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn every_operation_in_the_source_is_registered_once() -> TestResult {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut declared = 0usize;
    for file in std::fs::read_dir(source)? {
        let text = std::fs::read_to_string(file?.path())?;
        let count = |wanted: &dyn Fn(&str) -> bool| text.lines().filter(|l| wanted(l)).count();
        let direct = |line: &str| matches!(line, "operation! {" | "public_operation! {");
        let in_macro = count(&|line| line.starts_with(' ') && line.trim() == "operation! {");
        let uses = count(&|line| line.ends_with("_operations! {") && !line.starts_with("macro"));
        declared += count(&direct) + in_macro * uses;
    }
    let entries = oaktree_api::registry::entries();
    assert_eq!(entries.len(), declared);
    let mut routes: Vec<_> = entries.iter().map(|e| (e.spec.method.as_str(), e.spec.path)).collect();
    routes.sort_unstable();
    routes.dedup();
    assert_eq!(routes.len(), entries.len());
    for entry in entries {
        let schema = entry.input_schema();
        for name in entry.spec.path_parameters() {
            assert!(
                schema.pointer("/properties").and_then(|p| p.get(name)).is_some(),
                "{} has no input for path parameter {name}",
                entry.spec.name
            );
        }
    }
    Ok(())
}
