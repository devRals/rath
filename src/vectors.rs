use core::ops::*;

use crate::prelude::*;

pub type Vector<T, const S: usize> = Matrix<T, 1, S>;

/// Row vector methods
impl<const S: usize, N: Number> Vector<N, S> {
    pub const fn initial(val: N) -> Self {
        Vector::from_array([[val; S]])
    }

    pub fn dot(&self, rhs: Self) -> N {
        dot(self.nth_row(1), rhs.nth_row(1))
    }

    pub fn magnitude_squared(&self) -> N {
        self.into_iter().map(|&x| x * x).sum()
    }

    pub fn length_squared(&self) -> N {
        self.magnitude_squared()
    }
}

#[cfg(feature = "std")]
impl<const S: usize, F: Float> Vector<F, S> {
    pub fn magnitude(&self) -> F {
        F::sqrtf(self.magnitude_squared())
    }

    pub fn length(&self) -> F {
        self.magnitude()
    }

    pub fn normalized(&self) -> Self {
        *self / self.magnitude()
    }

    pub fn distance(&self, target: Self) -> F {
        let mut sum = F::ZERO;

        for (&x, y) in self.into_iter().zip(target) {
            let dist = x - y;
            let squared = dist * dist;
            sum += squared
        }

        sum.sqrtf()
    }
}

/// 2D Vector methods
impl<N: Number> Vector<N, 2> {
    pub fn cross(&self, rhs: Self) -> N {
        cross2d(self.nth_row(1), rhs.nth_row(1))
    }

    pub fn xy(&self) -> (N, N) {
        (self[0], self[1])
    }
}

/// 3D Vector methods
impl<N: Number> Vector<N, 3> {
    pub fn cross(&self, rhs: Self) -> Self {
        Matrix::from_array([cross3d(self.nth_row(1), rhs.nth_row(1))])
    }

    pub fn xyz(&self) -> (N, N, N) {
        (self[0], self[1], self[2])
    }
}

impl<N: Number> Vector<N, 4> {
    pub fn xyzw(&self) -> (N, N, N, N) {
        (self[0], self[1], self[2], self[3])
    }
}

impl<N: Number, const S: usize> From<[N; S]> for Vector<N, S> {
    fn from(value: [N; S]) -> Self {
        Vector::from_array([value])
    }
}

impl<N: Number, const S: usize> From<Vector<N, S>> for [N; S] {
    fn from(value: Vector<N, S>) -> Self {
        value.data[0]
    }
}

impl<N: Number, const C: usize> Add<[N; C]> for Vector<N, C> {
    type Output = Vector<N, C>;
    fn add(self, rhs: [N; C]) -> Self::Output {
        let mut new_vec = self;
        for i in 0..C {
            new_vec[i] += rhs[i]
        }
        new_vec
    }
}
impl<N: Number, const C: usize> Sub<[N; C]> for Vector<N, C> {
    type Output = Vector<N, C>;
    fn sub(self, rhs: [N; C]) -> Self::Output {
        let mut new_vec = self;
        for i in 0..C {
            new_vec[i] -= rhs[i]
        }
        new_vec
    }
}
