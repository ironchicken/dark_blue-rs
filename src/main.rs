use macroquad::prelude::*;

enum GameState {
    Menu,
    Playing,
    Paused,
    Quit,
}

struct World {
    player: Player,
    ground: Vec<Ground>,
    lava: Vec<Lava>,
    coins: Vec<Coin>,
}

impl World {
    fn new() -> Self {
        Self {
            player: Player { x: 0, y: 0 },
            ground: vec![],
            lava: vec![],
            coins: vec![],
        }
    }
}

struct Ground {
    x: i32,
    y: i32,
}

struct Player {
    x: i32,
    y: i32,
}

struct Lava {
    x: i32,
    y: i32,
}

struct Coin {
    x: i32,
    y: i32,
}

trait Update {
    fn update(&self, delta_time: f32);
}

impl Update for Ground {
    fn update(&self, delta_time: f32) {}
}

impl Update for Player {
    fn update(&self, delta_time: f32) {}
}

impl Update for Lava {
    fn update(&self, delta_time: f32) {}
}

impl Update for Coin {
    fn update(&self, delta_time: f32) {}
}

trait Render {
    fn render(&self);
}

impl Render for Ground {
    fn render(&self) {}
}

impl Render for Player {
    fn render(&self) {}
}

impl Render for Lava {
    fn render(&self) {}
}

impl Render for Coin {
    fn render(&self) {}
}

fn process_input(mut world: &World) {}

fn update(mut world: &World, delta_time: f32) {}

fn render(world: &World) {
    clear_background(BLUE);
}

#[macroquad::main("Dark Blue")]
async fn main() {
    let mut world = World::new();

    loop {
        let delta_time = get_frame_time();

        process_input(&world);
        update(&world, delta_time);
        render(&world);

        next_frame().await
    }
}
