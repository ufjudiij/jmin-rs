use jmin::minify_bytes;

#[test]
fn removes_whitespace_outside_strings() {
    let input = br#"{"a": 1}"#;
    let output = String::from_utf8(minify_bytes(input).unwrap()).unwrap();
    assert_eq!(output, r#"{"a":1}"#);
}
