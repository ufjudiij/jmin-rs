use std::io::{self, Read};
use jmin::{minify_bytes, minify_into, MinifyError};

#[test]
fn removes_whitespace_outside_strings() {
    let input = br#"{
  "a": 1,
  "b": [ true, false ]
}
"#;
    let output = String::from_utf8(minify_bytes(input).unwrap()).unwrap();
    assert_eq!(output, r#"{"a":1,"b":[true,false]}"#);
}

#[test]
fn preserves_spaces_inside_strings() {
    let input = br#"{ "message": "hello  world" }"#;
    let output = String::from_utf8(minify_bytes(input).unwrap()).unwrap();
    assert_eq!(output, r#"{"message":"hello  world"}"#);
}

#[test]
fn handles_escaped_quotes() {
    let input = br#"{"quote":"she said \"hi\"","slash":"a\\b"}"#;
    let output = String::from_utf8(minify_bytes(input).unwrap()).unwrap();
    assert_eq!(output, r#"{"quote":"she said \"hi\"","slash":"a\\b"}"#);
}

#[test]
fn preserves_key_order() {
    let input = br#"{"z":1,"a":2,"m":3}"#;
    let output = String::from_utf8(minify_bytes(input).unwrap()).unwrap();
    assert_eq!(output, r#"{"z":1,"a":2,"m":3}"#);
}

#[test]
fn reports_unterminated_string() {
    let err = minify_bytes(br#"{"a": "unfinished}"#).unwrap_err();
    assert!(matches!(err, MinifyError::UnterminatedString));
}

#[test]
fn handles_small_chunks() {
    struct OneByte<R>(R);

    impl<R: Read> Read for OneByte<R> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if buf.is_empty() {
                return Ok(0);
            }
            let mut one = [0_u8; 1];
            let read = self.0.read(&mut one)?;
            if read == 1 {
                buf[0] = one[0];
            }
            Ok(read)
        }
    }

    let mut output = Vec::new();
    let mut reader = OneByte(&br#"{ "a" : "b c" }"#[..]);
    minify_into(&mut reader, &mut output).unwrap();
    assert_eq!(String::from_utf8(output).unwrap(), r#"{"a":"b c"}"#);
}
