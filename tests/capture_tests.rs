use image::RgbaImage;
use snaptext::capture::crop_region;

#[test]
fn test_crop_region_valid() {
    let img = RgbaImage::new(200, 200);
    let cropped = crop_region(&img, 10, 10, 50, 50);
    assert!(cropped.is_ok());
    let cropped = cropped.unwrap();
    assert_eq!(cropped.width(), 50);
    assert_eq!(cropped.height(), 50);
}

#[test]
fn test_crop_region_full_image() {
    let img = RgbaImage::new(100, 100);
    let cropped = crop_region(&img, 0, 0, 100, 100);
    assert!(cropped.is_ok());
    let cropped = cropped.unwrap();
    assert_eq!(cropped.width(), 100);
    assert_eq!(cropped.height(), 100);
}

#[test]
fn test_crop_region_out_of_bounds() {
    let img = RgbaImage::new(100, 100);
    let result = crop_region(&img, 50, 50, 60, 60);
    assert!(result.is_err());
}

#[test]
fn test_crop_region_zero_origin() {
    let img = RgbaImage::new(100, 100);
    let cropped = crop_region(&img, 0, 0, 50, 50).unwrap();
    assert_eq!(cropped.width(), 50);
    assert_eq!(cropped.height(), 50);
}

#[test]
fn test_crop_region_single_pixel() {
    let img = RgbaImage::new(100, 100);
    let cropped = crop_region(&img, 50, 50, 1, 1).unwrap();
    assert_eq!(cropped.width(), 1);
    assert_eq!(cropped.height(), 1);
}
