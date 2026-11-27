use std::fmt::Write;

use itertools::Itertools;
use nom::{Offset, error::{VerboseError, VerboseErrorKind}};

pub fn convert_error(input: &[u8], error: VerboseError<&[u8]>) -> String {
    let mut result = String::new();

    writeln!(&mut result, "Parsing failed:").unwrap();

    for (pos, kind) in error.errors {
        match kind {
            VerboseErrorKind::Context(context) => writeln!(&mut result, "in {context}"),
            VerboseErrorKind::Nom(kind) => writeln!(&mut result, "at: {}", kind.description()),
            VerboseErrorKind::Char(char) => {
                match pos.first() {
                    Some(actual) => writeln!(&mut result, "expected {char}, got: {actual}"),
                    None => writeln!(&mut result, "expected {char}, got: eof")
                }
            }
        }.unwrap();

        let offset = input.offset(pos);
        let line_start = offset & !0xF;

        let line_start_width = "0x ".len() + line_start.checked_ilog(16).unwrap_or(0) as usize + 1;
        write!(&mut result, "{:width$}", " ", width = line_start_width).unwrap();
        writeln!(&mut result, "{:02X}", (0..=0xF).format(" ")).unwrap();

        let line = &input[line_start..=line_start + 0xF];
        write!(&mut result, "{:#0X} ", line_start).unwrap();
        writeln!(&mut result, "{:02X}", line.iter().format(" ")).unwrap();

        let line_offset = offset % 0xF;
        let caret_column = line_start_width + 1 + line_offset * "00 ".len();
        writeln!(&mut result, "{:>column$}", '^', column = caret_column).unwrap();
    }

    result
}