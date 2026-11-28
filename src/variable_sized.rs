use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

#[derive(Debug, Clone)]
pub struct VariableSizeBitmap {
    data: Vec<u8>,
    bitmap_obj_path: TokenStream,
}

impl VariableSizeBitmap {
    pub fn new(path: TokenStream) -> Self {
        Self {
            data: Vec::new(),
            bitmap_obj_path: path,
        }
    }

    fn resize_if_needed(&mut self, min_bits: usize) {
        if self.data.len() < min_bits.div_ceil(8) {
            let diff_bytes = (min_bits - self.data.len() * 8).div_ceil(8);
            self.data.extend((0..diff_bytes).map(|_| 0u8));
        }
    }

    pub fn set(&mut self, idx: usize) {
        self.resize_if_needed(idx + 1);
        let offset = idx % 8;
        let arr_idx = idx / 8;
        self.data[arr_idx] |= 1 << offset;
    }

    pub fn get(&self, idx: usize) -> bool {
        if idx >= self.data.len() * 8 {
            false
        } else {
            let offset = idx % 8;
            let arr_idx = idx / 8;
            (self.data[arr_idx] & 1 << offset) != 0
        }
    }

    pub fn clear(&mut self, idx: usize) {
        self.resize_if_needed(idx + 1);
        let offset = idx % 8;
        let arr_idx = idx / 8;
        self.data[arr_idx] &= !(1 << offset);
    }

    pub fn set_size(&mut self, size: usize) {
        self.resize_if_needed(size);
    }
}

impl ToTokens for VariableSizeBitmap {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let bytes = &self.data;
        let path = &self.bitmap_obj_path;

        tokens.extend(quote! {
            const {
                let bytes = [
                    #(
                        #bytes,
                    )*
                ];

                #path::Bitmap::new(bytes)
            }
        });
    }
}
