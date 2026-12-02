// Based on https://github.com/CommitteeOfZero/impacto/blob/master/src/character2d.cpp

use std::{ffi::CStr, fmt::{Display, Formatter}};

use itertools::Itertools;
use nom::{Parser, branch::alt, bytes::complete::{take, take_till}, character::complete::{char, u32}, combinator::{all_consuming, eof, map, map_res, value, verify}, error::context, multi::count, number::complete::{le_u16, le_u32}, sequence::{pair, preceded}};

use crate::{CharFormat, parsers::{DataPtr, IResult, le_u32_size, parse_block}};

#[derive(Debug)]
pub struct MvlData {
    states: Box<[State]>
}

impl CharFormat for MvlData {
    fn extension() -> &'static str {
        ".mvl"
    }

    fn parser<'input>() -> impl Parser<&'input [u8], Self, nom_supreme::error::ErrorTree<&'input [u8]>> {
        Self::parse
    }

    fn count_eyes(&self) -> usize {
        self.states.iter()
            .filter(|state| matches!(state.kind, StateKind::Eye(_)))
            .count() / 3
    }
}

impl MvlData {
    pub fn parse(input: &[u8]) -> IResult<&[u8], Self> {
        let (bytes, _) = le_u32(input)?;
        let (bytes, state_count) = le_u32_size(bytes)?;
        let (bytes, _) = take(0x68usize).parse(bytes)?;

        let (bytes, (_vertex_count, _vertex_offset)) = pair(le_u32_size, le_u32_size).parse(bytes)?;
        
        let (bytes, state_infos) = count(StateInfo::parse, state_count).parse(bytes)?;
        let states: Box<[State]> = state_infos
            .into_iter()
            .map(|info| {
                let indices = parse_block(input, info.indices, le_u16)?;
                Ok(State {
                    id: info.id,
                    kind: info.kind,
                    indices: indices.into_boxed_slice(),
                })
            }).try_collect()?;

        Ok((bytes, Self { states }))
    }
}

#[derive(Debug, Clone, Copy)]
struct StateInfo {
    id: u32,
    kind: StateKind,
    indices: DataPtr
}

#[derive(Debug, Clone)]
struct State {
    id: u32,
    kind: StateKind,
    indices: Box<[u16]>
}

#[expect(unused)]
#[derive(Debug, Clone, Copy)]
enum StateKind {
    Face,
    Eye(u32),
    Lip(u32)
}

impl StateKind {
    fn parse(str: &str) -> IResult<&str, Self> {
        let lip = map(
            preceded(char('L'), u32),
            StateKind::Lip
        );

        let eye = map(
            preceded(char('E'), u32),
            StateKind::Eye
        );

        let face = value(StateKind::Face, eof);
        let parser = alt((lip, eye, face));
        
        context("State Kind", parser).parse(str)
    }
}

impl StateInfo {
    fn parse(bytes: &[u8]) -> IResult<&[u8], Self> {
        let (str_start, indices) = map(
            pair(
                le_u32_size,
                le_u32_size
            ),
            |(count, offset)| DataPtr { count, offset }
        ).parse(bytes)?;

        // Example names: ARI_ALA01, ARI_ALA02L3
        let (bytes, name) = context(
            "C String",
            map_res(
                take(32usize),
                |bytes| anyhow::Ok(CStr::from_bytes_until_nul(bytes)?.to_str()?),
            ),
        ).parse(str_start)?;

        // Here we diverge from impacto behavior
        // Impacto starts parsing second character from the end of name
        // We start parsing at the first ascii digit
        // Both _should_ be equivalent if the expected invariants hold
        let parser = preceded(
            context(
                "Verify name is text",
                verify(
                    take_till(|c: char| c.is_ascii_digit()),
                    |name: &str| name.chars().all(|c| c.is_ascii_uppercase() || c == '_')
                ),
            ),
            map(
                pair(u32, StateKind::parse),
                |(id, kind)| StateInfo { id, kind, indices }
            )
        );
        
        let result = context(
            "Mvl State",
            all_consuming(parser)
        ).parse(name);

        // The text parser has &str locations; map them back to the binary
        // input before leaving the text parse.
        let (_, state) = result.map_err(|err| {
            err.map(|error| error
                .map_locations(|location| location.as_bytes()))
        })?;

        // We skip another 0x18 bytes, idk either
        let (bytes, _) = take(0x18usize)(bytes)?;

        Ok((bytes, state))
    }
}

impl Display for MvlData {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for state in &self.states {
            writeln!(f, "{state}")?;
        }

        Ok(())
    }
}

impl Display for State {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let State { id, kind, indices } = self;
        write!(f, "id: {id}, kind: {kind:?}, indices: [{}]", indices[..12].iter().format(", "))
    }
}