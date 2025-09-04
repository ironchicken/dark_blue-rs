use macroquad::prelude::*;

const BLOCK_SIZE: f32 = 16.0;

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
            player: Player { x: 0.0, y: 0.0 },
            ground: vec![],
            lava: vec![],
            coins: vec![],
        }
    }

    fn load_level(&mut self) {
        let width = screen_width();
        let height = screen_height();

        self.player.x = 2.0 * BLOCK_SIZE;
        self.player.y = height - (2.0 * BLOCK_SIZE);
    }
}

struct Ground {
    x: f32,
    y: f32,
}

struct Player {
    x: f32,
    y: f32,
}

struct Lava {
    x: f32,
    y: f32,
}

struct Coin {
    x: f32,
    y: f32,
}

trait Update {
    fn update(&mut self, delta_time: f32);
}

impl Update for Ground {
    fn update(&mut self, delta_time: f32) {}
}

impl Update for Player {
    fn update(&mut self, delta_time: f32) {}
}

impl Update for Lava {
    fn update(&mut self, delta_time: f32) {}
}

impl Update for Coin {
    fn update(&mut self, delta_time: f32) {}
}

trait Render {
    fn render(&self);
}

impl Render for Ground {
    fn render(&self) {}
}

impl Render for Player {
    fn render(&self) {
        draw_rectangle(self.x, self.y, BLOCK_SIZE, 2.0 * BLOCK_SIZE, BLACK);
    }
}

impl Render for Lava {
    fn render(&self) {}
}

impl Render for Coin {
    fn render(&self) {}
}

fn process_input(world: &mut World) {}

fn update(world: &mut World, delta_time: f32) {
    world.ground.iter_mut().for_each(|g| g.update(delta_time));
    world.player.update(delta_time);
    world.lava.iter_mut().for_each(|l| l.update(delta_time));
    world.coins.iter_mut().for_each(|c| c.update(delta_time));
}

fn render(world: &World) {
    clear_background(BLUE);

    world.ground.iter().for_each(|g| g.render());
    world.player.render();
    world.lava.iter().for_each(|l| l.render());
    world.coins.iter().for_each(|c| c.render());
}

#[macroquad::main("Dark Blue")]
async fn main() {
    let mut world = World::new();
    world.load_level();

    loop {
        let delta_time = get_frame_time();

        process_input(&mut world);
        update(&mut world, delta_time);
        render(&world);

        next_frame().await
    }
}
