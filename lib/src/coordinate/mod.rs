use std::{
    cmp::Ordering,
    fmt::Display,
    hash::{Hash, Hasher},
    num::TryFromIntError,
    ops::{Add, Sub},
};

pub trait CoordinateTypes {}

impl CoordinateTypes for u32 {}
impl CoordinateTypes for i32 {}

#[derive(Debug, Clone, Copy)]
pub struct Coordinate<T: CoordinateTypes> {
    pub x: T,
    pub y: T,
}

impl<T: CoordinateTypes> Coordinate<T> {
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    pub fn to_tuple(&self) -> (&T, &T) {
        (&self.x, &self.y)
    }
}

impl From<Coordinate<u32>> for Coordinate<i32> {
    fn from(value: Coordinate<u32>) -> Self {
        Self::new(value.x as i32, value.y as i32)
    }
}

impl From<&Coordinate<u32>> for Coordinate<i32> {
    fn from(value: &Coordinate<u32>) -> Self {
        Self::new(value.x as i32, value.y as i32)
    }
}

impl TryFrom<Coordinate<i32>> for Coordinate<u32> {
    type Error = TryFromIntError;
    fn try_from(value: Coordinate<i32>) -> Result<Self, Self::Error> {
        Ok(Self::new(value.x.try_into()?, value.y.try_into()?))
    }
}

impl TryFrom<&Coordinate<i32>> for Coordinate<u32> {
    type Error = TryFromIntError;
    fn try_from(value: &Coordinate<i32>) -> Result<Self, Self::Error> {
        Ok(Self::new(value.x.try_into()?, value.y.try_into()?))
    }
}

impl<T: CoordinateTypes + Hash> Hash for Coordinate<T> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.to_tuple().hash(h);
    }
}

impl<T: CoordinateTypes + PartialOrd> PartialOrd for Coordinate<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.to_tuple().partial_cmp(&other.to_tuple())
    }
}

impl<T: CoordinateTypes + Ord> Ord for Coordinate<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.to_tuple().cmp(&other.to_tuple())
    }
}

impl<T: CoordinateTypes + PartialEq> PartialEq for Coordinate<T> {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

impl<T: CoordinateTypes + Eq> Eq for Coordinate<T> {}

impl<T: CoordinateTypes + Add<Output = T>> Add for Coordinate<T> {
    type Output = Coordinate<T>;
    fn add(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<T: CoordinateTypes + Sub<Output = T>> Sub for Coordinate<T> {
    type Output = Coordinate<T>;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<T: CoordinateTypes + Display> Display for Coordinate<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
