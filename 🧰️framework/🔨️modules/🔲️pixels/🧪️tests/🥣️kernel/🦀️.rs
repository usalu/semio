//! 🥣️ Kernel laws of pixels that the library test target has no room for: flood and tiled flood beside their sources, JPEG rows, gaussian, sampling, decontamination and similar pixels.
#![cfg(test)]
#![allow(dead_code)]
#![allow(unexpected_cfgs)]

use semio_framework_pixels::decontaminate::DecontaminateJob;
use semio_framework_pixels::editing::similar::{erase_in_place,similar_selection};
use semio_framework_pixels::editing::{flood_selection,validate_extent,PixelEditError,PixelRect};
use semio_framework_pixels::gaussian::{weights,GaussianJob,Sharpening};
use semio_framework_pixels::jpeg_encoding::JpegRowEncoder;
use semio_framework_pixels::sample::{average,coverage};
use semio_framework_pixels::{image_decoding,RasterImage};

#[path = "../../✍️editing/🪣️flood/🦀️.rs"]
mod flood;
#[path = "../../✍️editing/🪣️flood/🧱️tiled/🦀️.rs"]
mod tiled;
#[path = "../../📸️jpeg/✍️encode/🧪️tests/🦀️.rs"]
mod jpeg_row_laws;
#[path = "../../🌫️gaussian/🧪️tests/🦀️.rs"]
mod gaussian_laws;
#[path = "../../💧️sample/🧪️tests/🦀️.rs"]
mod sample_laws;
#[path = "../../🧼️decontaminate/🧪️tests/🦀️.rs"]
mod decontaminate_laws;
#[path = "../../✍️editing/🧽️similar/🧪️tests/🦀️.rs"]
mod similar_laws;
