use std::fmt::Write;

use itertools::Itertools;
use nom::Offset;
use nom_supreme::error::{
    BaseErrorKind, ErrorTree, GenericErrorTree, StackContext,
};

fn write_hex_context(input: &[u8], offset: usize, result: &mut String) {
    let offset = offset.min(input.len());
    let line_start = offset & !0xF;

    let line_start_width = "0x ".len() + line_start.checked_ilog(16).unwrap_or(0) as usize + 1;
    write!(result, "{:width$}", " ", width = line_start_width).unwrap();
    writeln!(result, "{:02X}", (0..=0xF).format(" ")).unwrap();

    let line_end = (line_start + 16).min(input.len());
    let line = &input[line_start..line_end];
    write!(result, "{:#0X} ", line_start).unwrap();
    writeln!(result, "{:02X}", line.iter().format(" ")).unwrap();

    let line_offset = offset - line_start;
    let caret_column = line_start_width + 1 + line_offset * "00 ".len();
    writeln!(result, "{:>column$}", '^', column = caret_column).unwrap();
}

fn write_error(input: &[u8], error: &ErrorTree<usize>, result: &mut String) {
    match error {
        GenericErrorTree::Base { location, kind } => {
            match kind {
                BaseErrorKind::Expected(expected) => {
                    writeln!(result, "expected {expected}").unwrap();
                }
                BaseErrorKind::Kind(kind) => {
                    writeln!(result, "at: {}", kind.description()).unwrap();
                }
                BaseErrorKind::External(error) => {
                    writeln!(result, "external error: {error}").unwrap();
                }
            }
            write_hex_context(input, *location, result);
        }
        GenericErrorTree::Stack { base, contexts } => {
            for (_, context) in contexts.iter().rev() {
                match context {
                    StackContext::Context(context) => {
                        writeln!(result, "in {context}").unwrap();
                    }
                    StackContext::Kind(kind) => {
                        writeln!(result, "at: {}", kind.description()).unwrap();
                    }
                }
            }
            write_error(input, base, result);
        }
        GenericErrorTree::Alt(errors) => {
            writeln!(result, "one of:").unwrap();
            for (index, error) in errors.iter().enumerate() {
                if index != 0 {
                    writeln!(result, "or").unwrap();
                }
                write_error(input, error, result);
            }
        }
    }
}

pub fn convert_error(input: &[u8], error: ErrorTree<&[u8]>) -> String {
    let error = error.map_locations(|position| input.offset(position));
    let mut result = String::new();
    writeln!(&mut result, "Parsing failed:").unwrap();
    write_error(input, &error, &mut result);
    result
}