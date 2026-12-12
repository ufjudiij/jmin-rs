//! Streaming JSON whitespace minifier.
use std::fmt;
use std::io::{self, Read, Write};

#[derive(Debug)]
pub enum MinifyError {
    Io(io::Error),
    UnterminatedString,
}

impl fmt::Display for MinifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "i/o error: {err}"),
            Self::UnterminatedString => write!(f, "unterminated JSON string"),
        }
    }
}

impl std::error::Error for MinifyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::UnterminatedString => None,
        }
    }
}

impl From<io::Error> for MinifyError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

/// Copy `reader` to `writer`, dropping JSON whitespace outside strings.
pub fn minify_into<R: Read, W: Write>(mut reader: R, mut writer: W) -> Result<(), MinifyError> {
    let mut input = [0_u8; 8192];
    let mut output = Vec::with_capacity(8192);
    let mut in_string = false;
    let mut escaped = false;

    loop {
        let read = reader.read(&mut input)?;
        if read == 0 {
            break;
        }
        output.clear();
        for &byte in &input[..read] {
            if in_string {
                output.push(byte);
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if byte == b'"' {
                    in_string = false;
                }
            } else {
                match byte {
                    b'"' => {
                        in_string = true;
                        output.push(byte);
                    }
                    b' ' | b'\t' | b'\n' | b'\r' => {}
                    _ => output.push(byte),
                }
            }
        }
        writer.write_all(&output)?;
    }
    writer.flush()?;
    if in_string {
        return Err(MinifyError::UnterminatedString);
    }
    Ok(())
}

/// Convenience wrapper used by tests and small callers.
pub fn minify_bytes(input: &[u8]) -> Result<Vec<u8>, MinifyError> {
    let mut output = Vec::new();
    minify_into(input, &mut output)?;
    Ok(output)
}
