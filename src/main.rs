use macroquad::prelude::*;

enum GameState {
    Menu,
    Playing,
    Paused,
    Quit,
}

struct Level {
    player: Player,
    ground: Vec<Ground>,
    lava: Vec<Lava>,
    coins: Vec<Coin>,
    level_width: f32,
    level_height: f32,
    view_port_left: f32,
    view_port_top: f32,
    view_port_width: f32,
    view_port_height: f32,
}

impl Level {
    fn new() -> Self {
        Self {
            player: Player {
                position: Vec2 { x: 0.0, y: 0.0 },
            },
            ground: vec![],
            lava: vec![],
            coins: vec![],
            level_width: 0.0,
            level_height: 0.0,
            view_port_left: 0.0,
            view_port_top: 0.0,
            view_port_width: 0.0,
            view_port_height: 0.0,
        }
    }

    fn load_level(&mut self) {
        self.level_width = 100.0;
        self.level_height = 38.0;
        self.view_port_left = 0.0;
        self.view_port_top = 0.0;
        self.view_port_width = 50.0;
        self.view_port_height = 38.0;

        self.player.position.x = 0.0;
        self.player.position.y = self.level_height - 3.0;

        self.ground = vec![
            Ground {
                position: Vec2 {
                    x: 0.0,
                    y: self.level_height - 1.0,
                },
            },
            Ground {
                position: Vec2 {
                    x: 1.0,
                    y: self.level_height - 1.0,
                },
            },
        ];

        self.lava = vec![
            Lava {
                position: Vec2 {
                    x: 2.0,
                    y: self.level_height - 1.0,
                },
            },
            Lava {
                position: Vec2 {
                    x: 3.0,
                    y: self.level_height - 1.0,
                },
            },
        ];

        self.coins = vec![
            Coin {
                position: Vec2 {
                    x: 1.0,
                    y: self.level_height - 3.0,
                },
            },
            Coin {
                position: Vec2 {
                    x: 2.0,
                    y: self.level_height - 3.0,
                },
            },
        ];
    }
}

struct Ground {
    position: Vec2,
}

struct Player {
    position: Vec2,
}

struct Lava {
    position: Vec2,
}

struct Coin {
    position: Vec2,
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
    fn render(&self, block_size: Vec2);
}

impl Render for Ground {
    fn render(&self, block_size: Vec2) {
        draw_rectangle(
            self.position.x * block_size.x,
            self.position.y * block_size.y,
            block_size.x,
            block_size.y,
            LIGHTGRAY,
        );
    }
}

impl Render for Player {
    fn render(&self, block_size: Vec2) {
        draw_rectangle(
            self.position.x * block_size.x,
            self.position.y * block_size.y,
            block_size.x,
            2.0 * block_size.y,
            BLACK,
        );
    }
}

impl Render for Lava {
    fn render(&self, block_size: Vec2) {
        draw_rectangle(
            self.position.x * block_size.x,
            self.position.y * block_size.y,
            block_size.x,
            2.0 * block_size.y,
            RED,
        );
    }
}

impl Render for Coin {
    fn render(&self, block_size: Vec2) {
        draw_circle(
            self.position.x * block_size.x + (block_size.x / 2.0),
            self.position.y * block_size.y + (block_size.y / 2.0),
            0.30 * block_size.x,
            GOLD,
        );
    }
}

fn process_input(level: &mut Level) {}

fn update(level: &mut Level, delta_time: f32) {
    level.ground.iter_mut().for_each(|g| g.update(delta_time));
    level.player.update(delta_time);
    level.lava.iter_mut().for_each(|l| l.update(delta_time));
    level.coins.iter_mut().for_each(|c| c.update(delta_time));
}

fn render(level: &Level) {
    clear_background(BLUE);

    let width = screen_width();
    let height = screen_height();

    let block_size = Vec2 {
        x: width / level.view_port_width,
        y: height / level.view_port_height,
    };

    level.ground.iter().for_each(|g| g.render(block_size));
    level.player.render(block_size);
    level.lava.iter().for_each(|l| l.render(block_size));
    level.coins.iter().for_each(|c| c.render(block_size));
}

#[macroquad::main("Dark Blue")]
async fn main() {
    let mut level = Level::new();
    level.load_level();

    loop {
        let delta_time = get_frame_time();

        process_input(&mut level);
        update(&mut level, delta_time);
        render(&level);

        next_frame().await
    }
}
