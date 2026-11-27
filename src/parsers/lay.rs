// Based on https://github.com/CommitteeOfZero/impacto/blob/master/src/character2d.cpp

use std::fmt::{Display, Formatter};

use anyhow::bail;
use itertools::Itertools;
use nom::{Parser, bytes::complete::take, combinator::{map, map_res}, multi::count, number::complete::{le_f32, le_u32}, sequence::{pair, terminated, tuple}};

use crate::parsers::{DataPtr, IResult, le_u32_size, parse_block};

#[derive(Debug, Clone)]
pub struct LayData {
    states: Box<[State]>
}

impl LayData {
    pub fn parse(input: &[u8]) -> IResult<&[u8], Self> {
        let (bytes, state_count) = terminated(le_u32_size, le_u32).parse(input)?;
        let (_, state_infos) = count(StateInfo::parse, state_count).parse(bytes)?;

        let (data_block, _) = take(12 * state_count + 8)(input)?;
        let states: Box<[State]> = state_infos
           .into_iter()
           .map(|info| {
               let data_points = parse_block(data_block, info.data_ptr, DataPoint::parse)?
                   .into_boxed_slice();

                Ok(State {
                    face_id: info.face_id,
                    state_kind: info.state_kind,
                    data_points
                })
            }).try_collect()?;

        Ok((input, Self { states }))
    }
}

#[derive(Debug, Clone)]
struct State {
    face_id: u32,
    state_kind: StateKind,
    data_points: Box<[DataPoint]>
}

#[derive(Debug, Clone, Copy)]
struct DataPoint {
    tex_coord: Vec2,
    screen_coord: Vec2
}

const _: () = {
    if size_of::<DataPoint>() != 16 {
        panic!("DataPoint is not 16 bytes");
    }
};

impl DataPoint {
    fn parse(bytes: &[u8]) -> IResult<&[u8], Self> {
        map(
            pair(Vec2::parse, Vec2::parse),
            |(screen_coord, tex_coord)| Self { screen_coord, tex_coord }
        ).parse(bytes)
    }
}

#[derive(Debug, Clone, Copy)]
struct Vec2 {
    x: f32,
    y: f32
}

impl Vec2 {
    fn parse(bytes: &[u8]) -> IResult<&[u8], Self> {
        map(
            pair(le_f32, le_f32),
            |(x, y)| Self { x, y }
        ).parse(bytes)
    }
}

#[derive(Debug, Clone, )]
struct StateInfo {
    face_id: u32,
    state_kind: StateKind,
    data_ptr: DataPtr
}

#[expect(unused)]
#[derive(Debug, Clone, Copy)]
enum StateKind {
    Face,
    Eye(u16),
    Lip(u16)
}

impl TryFrom<u16> for StateKind {
    type Error = anyhow::Error;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        Ok(match value {
            1 => StateKind::Face,
            value if (value >> 12) & 1 == 1 => StateKind::Lip(value & 0b11),
            value if (value >> 13) & 1 == 1 => StateKind::Eye(value & 0b11),
            _ => bail!("Failed to parse face kind from id: {value}")
        })
    }
}

impl StateInfo {
    fn parse(bytes: &[u8]) -> IResult<&[u8], Self> {
        let (bytes, ((face_id, state_kind), data_ptr)) = pair(
            map_res(
                le_u32,
                |id| {
                    let face_id = (id >> 16) & 0xFFFF;
                    let state_kind = StateKind::try_from((id >> 16) as u16)?;
                    anyhow::Ok((face_id, state_kind))
                }
            ),
            map(
                pair(
                    le_u32_size,
                    le_u32_size
                ),
                |(offset, count)| DataPtr { offset, count }
            )
        ).parse(bytes)?;

        Ok((bytes, Self { face_id, state_kind, data_ptr }))
    }
}

impl Display for LayData {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for state in &self.states {
            writeln!(f, "{state}")?;
        }
        Ok(())
    }
}

impl Display for State {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "face_id: {}, kind: {:?}", self.face_id, self.state_kind)//, self.data_points[..3].iter().format(", "))
    }
}

impl Display for DataPoint {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let Self { tex_coord, screen_coord } = self;
        write!(f, "{tex_coord} @ {screen_coord}")
    }
}

impl Display for Vec2 {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let Self { x, y } = self;
        write!(f, "({x}, {y})")
    }
}