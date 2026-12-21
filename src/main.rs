use macroquad::prelude::*;

const TILE_SIZE: f32 = 40.0;

const APPLE_SIZE: f32 = TILE_SIZE / 2.0;
const APPLE_START_POS: f32 = APPLE_SIZE * 2.0;

const SNAKE_VELOCITY: f32 = 500.0;
const SNAKE_START_POS: f32 = TILE_SIZE * 5.0;

pub struct Position {
    x: f32,
    y: f32
}

pub struct Snake {
    color: macroquad::color::Color,
    pos: Position,
    width: f32,
    height: f32,
    tails: u32,
    score: u32
}

pub struct Apple {
    consumed: bool,
    pos: Position,
    width: f32,
    height: f32
}

impl Apple {

    fn init() -> Apple {
        Apple {
            consumed: false,
            pos: Position { x: APPLE_START_POS, y: APPLE_START_POS },
            width: APPLE_SIZE,
            height: APPLE_SIZE
        }
    }

    fn spawn_apple(&self) {
        draw_rectangle(self.pos.x, self.pos.y, self.width, self.height,WHITE);
    }
}


impl Snake {

    fn init(color: macroquad::color::Color) -> Snake {
        
        Snake {
            color: color,
            pos: Position { x: SNAKE_START_POS, y: SNAKE_START_POS },
            width: TILE_SIZE,
            height: TILE_SIZE,
            tails: 1,
            score: 0
        }
    }

    fn draw_snake(&self) {

        draw_rectangle(self.pos.x, 
            self.pos.y, 
            self.width, 
            self.height, 
            WHITE);    
        }

    fn mv(&mut self, delta: f32) {

        if is_key_down(KeyCode::Right) {
            self.pos.x += SNAKE_VELOCITY * delta;
        }

        if is_key_down(KeyCode::Left) {
            self.pos.x -= SNAKE_VELOCITY * delta;
        }

        if is_key_down(KeyCode::Down) {
            self.pos.y += SNAKE_VELOCITY * delta;
        }

        if is_key_down(KeyCode::Up) {
            self.pos.y -= SNAKE_VELOCITY * delta;
        }
    }

    fn check_bounderies(&mut self) {
        if self.pos.y > screen_height() {
            self.pos.y = 0.0;
        } 
        
        if self.pos.y + TILE_SIZE < 0.0 {
            self.pos.y = screen_height();
        }
        
        if self.pos.x + TILE_SIZE < 0.0 {
            self.pos.x = screen_width() - TILE_SIZE;
        }
        
        if self.pos.x + TILE_SIZE > screen_width() {
            self.pos.x = 0.0;
        }
    }

    fn eat_apple(&self, apple: &Apple) {

    }

}

#[macroquad::main("Snake game")]
async fn main() {
    let mut snake: Snake = Snake::init(WHITE);
    let apple: Apple = Apple::init();

    loop {
        clear_background(BLACK);

        let delta: f32 = get_frame_time();

        apple.spawn_apple();

        snake.draw_snake();

        snake.mv(delta);

        snake.check_bounderies();

        snake.eat_apple(&apple);

        next_frame().await
    }
}