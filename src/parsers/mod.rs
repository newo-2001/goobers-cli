use nom::{Parser, bytes::complete::take, combinator::{all_consuming, map}, error::ParseError, multi::count, number::complete::le_u32};
use nom_supreme::error::ErrorTree;

pub mod lay;
pub mod mvl;

type IResult<I, T> = nom::IResult<I, T, ErrorTree<I>>;

#[derive(Debug, Clone, Copy)]
struct DataPtr {
    offset: usize,
    count: usize
}

fn le_u32_size(bytes: &[u8]) -> IResult<&[u8], usize> {
    map(
        le_u32,
        |num| num as usize
    ).parse(bytes)
}

fn parse_block<'input, T, E, F>(input: &'input [u8], ptr: DataPtr, parser: F) -> Result<Vec<T>, nom::Err<E>> where
    F: Parser<&'input [u8], T, E>,
    E: ParseError<&'input [u8]>
{
    let (after_offset, _) = take(ptr.offset)(input)?;
    let byte_len = ptr.count * std::mem::size_of::<T>();

    let (_, block) = take(byte_len)(after_offset)?;
    let (_, values) = all_consuming(count(parser, ptr.count)).parse(block)?;

    Ok(values)
}