use crate::{RowVector, SquareMatrix, number::Number};

pub fn dot<T, const N: usize>(arr1: [T; N], arr2: [T; N]) -> T
where
    T: Number,
{
    arr1.into_iter()
        .zip(arr2.into_iter())
        .map(|(a, b)| a * b)
        .sum()
}

pub const fn vec2<N: Number>(x: N, y: N) -> RowVector<2, N> {
    RowVector::from_array([[x, y]])
}
pub const fn vec3<N: Number>(x: N, y: N, z: N) -> RowVector<3, N> {
    RowVector::from_array([[x, y, z]])
}
pub const fn vec4<N: Number>(x: N, y: N, z: N, w: N) -> RowVector<4, N> {
    RowVector::from_array([[x, y, z, w]])
}

pub const fn mat2<N: Number>(x: [N; 2], y: [N; 2]) -> SquareMatrix<2, N> {
    SquareMatrix::from_array([x, y])
}
pub const fn mat3<N: Number>(x: [N; 3], y: [N; 3], z: [N; 3]) -> SquareMatrix<3, N> {
    SquareMatrix::from_array([x, y, z])
}
pub const fn mat4<N: Number>(x: [N; 4], y: [N; 4], z: [N; 4], w: [N; 4]) -> SquareMatrix<4, N> {
    SquareMatrix::from_array([x, y, z, w])
}

pub(crate) mod helpers {
    pub fn next_permutation<const S: usize>(permutation: &mut [usize; S]) -> bool {
        if S < 2 {
            return false;
        }

        let mut i = S - 1;

        while i > 0 && permutation[i - 1] >= permutation[i] {
            i -= 1;
        }

        if i == 0 {
            return false;
        }

        let pivot = i - 1;
        let mut j = S - 1;

        while permutation[j] <= permutation[pivot] {
            j -= 1;
        }

        permutation.swap(pivot, j);
        permutation[i..].reverse();

        true
    }
}
