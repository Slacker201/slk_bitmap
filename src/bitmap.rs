#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bitmap<const N: usize> {
    data: [u8; N],
}

impl<const N: usize> Bitmap<N> {
    #[inline]
    pub const fn new(data: [u8; N]) -> Self {
        Self { data }
    }
    /// Panics if out of range
    #[inline]
    pub const fn set(&mut self, idx: usize) {
        let offset = idx % 8;
        let arr_idx = idx / 8;
        self.data[arr_idx] |= 1 << offset;
    }

    /// Panics if out of range
    #[inline]
    pub const fn get(&self, idx: usize) -> bool {
        let offset = idx % 8;
        let arr_idx = idx / 8;
        self.data[arr_idx] & (1 << offset) != 0
    }

    /// Panics if out of range
    #[inline]
    pub const fn clear(&mut self, idx: usize) {
        let offset = idx % 8;
        let arr_idx = idx / 8;
        self.data[arr_idx] &= !(1 << offset);
    }

    /// Panics if out of range
    #[inline]
    pub const fn flip(&mut self, idx: usize) {
        if self.get(idx) {
            self.clear(idx);
        } else {
            self.set(idx);
        }
    }

    /// Does not panic
    ///
    /// Returns true if self & other != 0
    #[inline]
    pub const fn contains(&self, other: &Self) -> bool {
        let mut idx = 0;
        loop {
            if idx == N {
                break false;
            }
            if self.get_byte(idx) & other.get_byte(idx) != 0 {
                break true;
            }
            idx += 1;
        }
    }
    #[inline]
    pub const fn excludes(&self, other: &Self) -> bool {
        !self.contains(other)
    }
    #[inline]
    const fn set_byte(&mut self, idx: usize, byte: u8) {
        self.data[idx] = byte;
    }
    #[inline]
    const fn get_byte(&self, idx: usize) -> u8 {
        self.data[idx]
    }
}

impl<const N: usize> core::ops::BitAnd for Bitmap<N> {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        let mut idx = 0;
        let mut map = Self::default();
        loop {
            if idx == N {
                break map;
            }
            map.set_byte(idx, self.get_byte(idx) & rhs.get_byte(idx));
            idx += 1;
        }
    }
}

impl<const N: usize> core::ops::BitOr for Bitmap<N> {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        let mut idx = 0;
        let mut map = Self::default();
        loop {
            if idx == N {
                break map;
            }
            map.set_byte(idx, self.get_byte(idx) | rhs.get_byte(idx));
            idx += 1;
        }
    }
}

impl<const N: usize> core::ops::BitAndAssign for Bitmap<N> {
    fn bitand_assign(&mut self, rhs: Self) {
        let mut idx = 0;
        loop {
            if idx == N {
                break;
            }
            self.set_byte(idx, self.get_byte(idx) & rhs.get_byte(idx));
            idx += 1;
        }
    }
}

impl<const N: usize> core::ops::BitOrAssign for Bitmap<N> {
    fn bitor_assign(&mut self, rhs: Self) {
        let mut idx = 0;
        loop {
            if idx == N {
                break;
            }
            self.set_byte(idx, self.get_byte(idx) | rhs.get_byte(idx));
            idx += 1;
        }
    }
}

impl<const N: usize> Default for Bitmap<N> {
    fn default() -> Self {
        Self { data: [0; N] }
    }
}

macro_rules! gen_copy {
    ($($value: literal,)*) => {
        $(
            impl Copy for Bitmap<$value> {}
        )*
    };
}

gen_copy! {
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
}
