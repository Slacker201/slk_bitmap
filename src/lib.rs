mod bitmap;
pub use bitmap::Bitmap;

#[cfg(feature = "syn")]
mod to_tokens;
#[cfg(feature = "syn")]
pub use to_tokens::VariableSizeBitmap;

#[test]
fn test() {
    let mut bitmap: Bitmap<2> = Bitmap::default();
    let mut bitmap2: Bitmap<2> = Bitmap::default();

    bitmap.flip(14);
    bitmap2.set(15);

    assert!(bitmap.excludes(&bitmap2));

    bitmap |= bitmap2;

    assert!(bitmap.contains(&bitmap2));

    assert!(bitmap.get(14));
    assert!(bitmap.get(15));
}
