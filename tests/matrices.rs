use rals_math::prelude::*;

// --- Constructors ---

#[test]
fn from_array_preserves_values() {
    let m = Matrix::<2, 2, i32>::from_array([[1, 2], [3, 4]]);

    assert_eq!(m.as_array(), [[1, 2], [3, 4]]);
}

#[test]
fn zeros_returns_zero_matrix() {
    let m = Matrix::<2, 3, i32>::zeros();

    assert_eq!(m.as_array(), [[0, 0, 0], [0, 0, 0],]);
}

#[test]
fn ones_returns_matrix_of_ones() {
    let m = Matrix::<2, 3, i32>::ones();

    assert_eq!(m.as_array(), [[1, 1, 1], [1, 1, 1],]);
}

#[test]
fn identity_returns_identity_matrix() {
    let m = Matrix::<3, 3, i32>::identity();

    assert_eq!(m.as_array(), [[1, 0, 0], [0, 1, 0], [0, 0, 1],]);
}

// --- Indexing ---

#[test]
fn tuple_indexing_works() {
    let m = Matrix::<2, 2, i32>::from_array([[1, 2], [3, 4]]);

    assert_eq!(m[(0, 0)], 1);
    assert_eq!(m[(0, 1)], 2);
    assert_eq!(m[(1, 0)], 3);
    assert_eq!(m[(1, 1)], 4);
}

#[test]
fn flat_indexing_works() {
    let m = Matrix::<2, 3, i32>::from_array([[1, 2, 3], [4, 5, 6]]);

    assert_eq!(m[0], 1);
    assert_eq!(m[1], 2);
    assert_eq!(m[2], 3);
    assert_eq!(m[3], 4);
    assert_eq!(m[4], 5);
    assert_eq!(m[5], 6);
}

#[test]
fn mutable_indexing_works() {
    let mut m = Matrix::<2, 2, i32>::zeros();

    m[(1, 0)] = 7;
    m[3] = 9;

    assert_eq!(m.as_array(), [[0, 0], [7, 9],]);
}

// --- Rows and columns ---

#[test]
fn nth_row_returns_correct_row() {
    let m = Matrix::<2, 3, i32>::from_array([[1, 2, 3], [4, 5, 6]]);

    assert_eq!(m.nth_row(1), [1, 2, 3]);
    assert_eq!(m.nth_row(2), [4, 5, 6]);
}

#[test]
fn nth_column_returns_correct_column() {
    let m = Matrix::<2, 3, i32>::from_array([[1, 2, 3], [4, 5, 6]]);

    assert_eq!(m.nth_column(1), [1, 4]);
    assert_eq!(m.nth_column(2), [2, 5]);
    assert_eq!(m.nth_column(3), [3, 6]);
}

// --- Flattening ---

#[test]
fn as_flat_slice_works() {
    let m = Matrix::<2, 2, i32>::from_array([[1, 2], [3, 4]]);

    assert_eq!(m.as_flat_slice(), &[1, 2, 3, 4]);
}

// --- Trace ---

#[test]
fn trace_returns_sum_of_diagonal() {
    let m = Matrix::<3, 3, i32>::from_array([[1, 2, 3], [4, 5, 6], [7, 8, 9]]);

    assert_eq!(m.trace(), 15);
}

#[test]
fn trace_of_zero_matrix_is_zero() {
    let m = Matrix::<3, 3, i32>::zeros();

    assert_eq!(m.trace(), 0);
}

// --- Addition ---

#[test]
fn addition_works() {
    let a = Matrix::<2, 2, i32>::from_array([[1, 2], [3, 4]]);

    let b = Matrix::<2, 2, i32>::from_array([[5, 6], [7, 8]]);

    assert_eq!((a + b).as_array(), [[6, 8], [10, 12],]);
}

#[test]
fn add_assign_works() {
    let mut a = Matrix::<2, 2, i32>::from_array([[1, 2], [3, 4]]);

    a += Matrix::from_array([[5, 6], [7, 8]]);

    assert_eq!(a.as_array(), [[6, 8], [10, 12],]);
}

// --- Subtraction ---

#[test]
fn subtraction_works() {
    let a = Matrix::<2, 2, i32>::from_array([[5, 6], [7, 8]]);

    let b = Matrix::<2, 2, i32>::from_array([[1, 2], [3, 4]]);

    assert_eq!((a - b).as_array(), [[4, 4], [4, 4],]);
}

#[test]
fn sub_assign_works() {
    let mut a = Matrix::<2, 2, i32>::from_array([[5, 6], [7, 8]]);

    a -= Matrix::from_array([[1, 2], [3, 4]]);

    assert_eq!(a.as_array(), [[4, 4], [4, 4],]);
}

// --- Scalar multiplication ---

#[test]
fn scalar_multiplication_works() {
    let m = Matrix::<2, 2, i32>::from_array([[1, 2], [3, 4]]);

    assert_eq!((m * 2).as_array(), [[2, 4], [6, 8],]);
}

#[test]
fn scalar_mul_assign_works() {
    let mut m = Matrix::<2, 2, i32>::from_array([[1, 2], [3, 4]]);

    m *= 2;

    assert_eq!(m.as_array(), [[2, 4], [6, 8],]);
}

// --- Scalar division ---

#[test]
fn scalar_division_works() {
    let m = Matrix::<2, 2, i32>::from_array([[8, 10], [12, 14]]);

    assert_eq!((m / 2).as_array(), [[4, 5], [6, 7],]);
}

#[test]
fn scalar_div_assign_works() {
    let mut m = Matrix::<2, 2, i32>::from_array([[8, 10], [12, 14]]);

    m /= 2;

    assert_eq!(m.as_array(), [[4, 5], [6, 7],]);
}

// --- Matrix multiplication ---

#[test]
fn matrix_multiplication_works() {
    let a = Matrix::<2, 3, i32>::from_array([[1, 2, 3], [4, 5, 6]]);

    let b = Matrix::<3, 2, i32>::from_array([[7, 8], [9, 10], [11, 12]]);

    let result = a * b;

    assert_eq!(result.as_array(), [[58, 64], [139, 154],]);
}

#[test]
fn multiplication_by_identity_preserves_matrix() {
    let a = Matrix::<2, 2, i32>::from_array([[1, 2], [3, 4]]);

    let result = a * Matrix::identity();

    assert_eq!(result.as_array(), [[1, 2], [3, 4],]);
}

// --- Determinant ---

#[test]
fn determinant_of_1x1_works() {
    let m = Matrix::<1, 1, i32>::from_array([[5]]);

    assert_eq!(m.determinant(), 5);
}

#[test]
fn determinant_of_2x2_works() {
    let m = Matrix::<2, 2, i32>::from_array([[1, 2], [3, 4]]);

    assert_eq!(m.determinant(), -2);
}

#[test]
fn determinant_of_3x3_works() {
    let m = Matrix::<3, 3, i32>::from_array([[6, 1, 1], [4, -2, 5], [2, 8, 7]]);

    assert_eq!(m.determinant(), -306);
}

#[test]
fn determinant_of_identity_is_one() {
    let m = Matrix::<4, 4, i32>::identity();

    assert_eq!(m.determinant(), 1);
}

#[test]
fn determinant_of_singular_matrix_is_zero() {
    let m = Matrix::<3, 3, i32>::from_array([[1, 2, 3], [2, 4, 6], [1, 1, 1]]);

    assert_eq!(m.determinant(), 0);
}

// --- Iterator behavior ---

#[test]
fn owned_iterator_flattens_matrix() {
    let m = Matrix::<2, 2, i32>::from_array([[1, 2], [3, 4]]);

    let values: Vec<_> = m.into_iter().collect();

    assert_eq!(values, [1, 2, 3, 4]);
}

#[test]
fn reference_iterator_flattens_matrix() {
    let m = Matrix::<2, 2, i32>::from_array([[1, 2], [3, 4]]);

    let values: Vec<_> = (&m).into_iter().copied().collect();

    assert_eq!(values, [1, 2, 3, 4]);
}
