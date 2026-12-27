//! Numeric, minute-resolution history. Fixed slots give a hard limit even
//! after many restarts. A time stamp validates every reused slot.
use crate::*;
use std::{
    fs::OpenOptions,
    io::{self, Read, Seek, SeekFrom, Write},
};
const SLOTS: i64 = 7 * 24 * 60;
const WIDTH: usize = 36;
#[derive(Clone, Copy)]
pub struct Point {
    pub at: i64,
    pub values: [Option<f32>; 7],
}
impl Point {
    pub fn from_sample(s: &Sample) -> Self {
        Self {
            at: s.at,
            values: std::array::from_fn(|i| s.metric(i)),
        }
    }
    fn encode(self) -> [u8; WIDTH] {
        let mut bytes = [0; WIDTH];
        bytes[..8].copy_from_slice(&self.at.to_le_bytes());
        for (dst, val) in bytes[8..]
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(self.values)
        {
            *dst = val.unwrap_or(f32::NAN).to_le_bytes()
        }
        bytes
    }
    fn decode(b: &[u8; WIDTH]) -> Self {
        let at = i64::from_le_bytes(b[..8].try_into().expect("fixed timestamp"));
        let chunks = b[8..].as_chunks::<4>().0;
        let values = std::array::from_fn(|i| {
            let v = f32::from_le_bytes(chunks[i]);
            (v.is_finite() && v >= 0.).then_some(v)
        });
        Self { at, values }
    }
    pub fn write(self) -> io::Result<()> {
        let dir = destination();
        std::fs::create_dir_all(&dir)?;
        let mut f = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join("minutes.bin"))?;
        let slot = (self.at / 60000).rem_euclid(SLOTS);
        f.seek(SeekFrom::Start(slot as u64 * WIDTH as u64))?;
        f.write_all(&self.encode())
    }
    pub fn load(at: i64) -> io::Result<Vec<Self>> {
        let mut bytes = Vec::new();
        std::fs::File::open(destination().join("minutes.bin"))?
            .take((SLOTS as usize * WIDTH) as u64)
            .read_to_end(&mut bytes)?;
        let mut points: Vec<_> = bytes
            .as_chunks::<WIDTH>()
            .0
            .iter()
            .map(Self::decode)
            .filter(|p| p.at > at - SLOTS * 60000 && p.at <= at)
            .collect();
        points.sort_unstable_by_key(|p| p.at);
        Ok(points)
    }
}
#[test]
fn roundtrip() {
    let p = Point {
        at: 12345,
        values: [Some(1.), Some(42.), None, None, None, None, None],
    };
    let b = p.encode();
    assert_eq!(Point::decode(&b).values, p.values);
    assert_eq!(Point::decode(&b).at, 12345);
}
