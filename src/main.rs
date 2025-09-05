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
                target_position: Vec2 { x: 0.0, y: 0.0 },
                render_position: Vec2 { x: 0.0, y: 0.0 },
                velocity: Vec2 { x: 0.0, y: 0.0 },
                state: PlayerState::Idle,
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

    fn load_level(&mut self, width: f32, height: f32) {
        self.level_width = 100.0;
        self.level_height = 38.0;
        self.view_port_left = 0.0;
        self.view_port_top = 0.0;
        self.view_port_width = 50.0;
        self.view_port_height = 38.0;

        let block_size = Vec2 {
            x: width / self.view_port_width,
            y: height / self.view_port_height,
        };

        self.player.position.x = 0.0;
        self.player.position.y = self.level_height - 3.0;
        self.player.render_position.x = 0.0;
        self.player.render_position.y = (self.level_height - 3.0) * block_size.y;
        self.player.target_position.x = 1.0;
        self.player.target_position.y = self.level_height - 3.0;
        self.player.velocity.x = 5.0;
        self.player.velocity.y = 0.0;
        self.player.state = PlayerState::Walking;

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

#[derive(Eq, PartialEq)]
enum PlayerState {
    Idle,
    Walking,
    Jumping,
    Falling,
}

struct Player {
    position: Vec2,
    target_position: Vec2,
    render_position: Vec2,
    velocity: Vec2,
    state: PlayerState,
}

struct Lava {
    position: Vec2,
}

struct Coin {
    position: Vec2,
}

trait Update {
    fn update(&mut self, delta_time: f32, block_size: Vec2);
}

impl Update for Ground {
    fn update(&mut self, delta_time: f32, block_size: Vec2) {}
}

impl Update for Player {
    fn update(&mut self, delta_time: f32, block_size: Vec2) {
        if self.state == PlayerState::Walking {
            self.render_position.x += (self.velocity.x * block_size.x) * delta_time;
            self.render_position.y += (self.velocity.y * block_size.y) * delta_time;
            println!("({},{})", self.render_position.x, self.render_position.y);
        }
    }
}

impl Update for Lava {
    fn update(&mut self, delta_time: f32, block_size: Vec2) {}
}

impl Update for Coin {
    fn update(&mut self, delta_time: f32, block_size: Vec2) {}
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
            self.render_position.x,
            self.render_position.y,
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

fn update(level: &mut Level, delta_time: f32, block_size: Vec2) {
    level
        .ground
        .iter_mut()
        .for_each(|g| g.update(delta_time, block_size));
    level.player.update(delta_time, block_size);
    level
        .lava
        .iter_mut()
        .for_each(|l| l.update(delta_time, block_size));
    level
        .coins
        .iter_mut()
        .for_each(|c| c.update(delta_time, block_size));
}

fn render(level: &Level, block_size: Vec2) {
    clear_background(BLUE);

    level.ground.iter().for_each(|g| g.render(block_size));
    level.player.render(block_size);
    level.lava.iter().for_each(|l| l.render(block_size));
    level.coins.iter().for_each(|c| c.render(block_size));
}

#[macroquad::main("Dark Blue")]
async fn main() {
    let mut level = Level::new();

    let width = screen_width();
    let height = screen_height();

    level.load_level(width, height);

    loop {
        let delta_time = get_frame_time();
        let width = screen_width();
        let height = screen_height();

        let block_size = Vec2 {
            x: width / level.view_port_width,
            y: height / level.view_port_height,
        };

        process_input(&mut level);
        update(&mut level, delta_time, block_size);
        render(&level, block_size);

        next_frame().await
    }
}
