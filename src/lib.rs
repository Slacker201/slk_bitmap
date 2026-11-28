mod bitmap;

pub use bitmap::Bitmap;


#[test]
fn test() {
    let mut bitmap: Bitmap<2> = Bitmap::new();
    let mut bitmap2: Bitmap<2> = Bitmap::new();
    

    bitmap.flip(14);
    bitmap2.set(15);

    assert!(bitmap.excludes(&bitmap2));

    bitmap |= bitmap2;

    
    assert!(bitmap.contains(&bitmap2));

    assert!(bitmap.get(13));
    assert!(bitmap.get(15));
}