use macroquad::prelude::*;

#[macroquad::main("Dark Blue")]
async fn main() {
    loop {
        clear_background(BLUE);
        next_frame().await
    }
}
