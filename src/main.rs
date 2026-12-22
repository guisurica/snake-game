use macroquad::prelude::*;

const TILE_SIZE: f32 = 30.0;
const TEXT_SIZE: f32 = TILE_SIZE - 4.0;
const APPLE_SIZE: f32 = TILE_SIZE / 2.0;

const SNAKE_START_POS: f32 = TILE_SIZE * 5.0;

#[derive(Debug, PartialEq)]
enum Direction {
    Right,
    Left,
    Down,
    Up
}

#[derive(Debug)]
pub struct Position {
    x: f32,
    y: f32
}

#[derive(Debug)]
pub struct Tail {
    pos: Position
}

#[derive(Debug)]
pub struct Snake {
    color: macroquad::color::Color,
    pos: Position,
    width: f32,
    height: f32,
    score: u32,
    direction: Direction,

    tails: Vec<Tail>
}

#[derive(Debug)]
pub struct Apple {
    consumed: bool,
    pos: Position,
    width: f32,
    height: f32
}


impl Apple {
    fn init(pos: Position) -> Apple {
        Apple {
            consumed: false,
            height: APPLE_SIZE,
            width: APPLE_SIZE,
            pos: pos
        }
    }

    fn draw_apple(&self) {
        draw_rectangle(self.pos.x, self.pos.y, self.width, self.height, RED);
    }
}

impl Snake {

    fn init(color: macroquad::color::Color) -> Snake {
        
        Snake {
            color: color,
            pos: Position { x: SNAKE_START_POS, y: SNAKE_START_POS },
            width: TILE_SIZE,
            height: TILE_SIZE,
            score: 0,
            direction: Direction::Right,
            tails: Vec::new()
        }
    }

    fn draw_snake(&self) {

        draw_rectangle(self.pos.x, 
            self.pos.y, 
            self.width, 
            self.height, 
            BLUE);    
    
        for tail in &self.tails {
            draw_rectangle(tail.pos.x, tail.pos.y, self.width, self.height, self.color);
        }
    }

    fn score(&mut self) {
        self.score += 1;
    }

    fn check_body_collision(&self) -> bool {
        self.tails.iter().any(|tail| {
            self.pos.x < tail.pos.x + TILE_SIZE
                && self.pos.x + TILE_SIZE > tail.pos.x
                && self.pos.y + TILE_SIZE < tail.pos.y + TILE_SIZE
                && self.pos.y + TILE_SIZE > tail.pos.y
        })
    }

    fn mv(&mut self, delta: f32) {

        self.change_direction();

        let snake_vel = TILE_SIZE * 10.0 * delta;

        let mut previus_position: Position = Position {
            x: self.pos.x,
            y: self.pos.y
        };

        self.mv_head(snake_vel);

        for tail in self.tails.iter_mut() {
            std::mem::swap(&mut tail.pos, &mut previus_position);
        }
        self.check_body_collision();
    }

    fn mv_head(&mut self, delta: f32) {
        match self.direction {
            Direction::Right => self.pos.x += delta,
            Direction::Left => self.pos.x -= delta,
            Direction::Down => self.pos.y += delta,
            Direction::Up => self.pos.y -= delta,
        }
    }

    fn change_direction(&mut self) {
        if is_key_pressed(KeyCode::Right) {
            self.direction = Direction::Right;
        }

        if is_key_pressed(KeyCode::Left) {
            self.direction = Direction::Left;
        }

        if is_key_pressed(KeyCode::Down) {
            self.direction = Direction::Down;
        }

        if is_key_pressed(KeyCode::Up) {
            self.direction = Direction::Up;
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

    fn grow(&mut self) {
        let tail = Tail {
            pos: Position {
                y: self.pos.x - TILE_SIZE,
                x: self.pos.y - TILE_SIZE
            }
        };

        self.tails.push(tail);
    }

    fn ate_apple(&mut self, apple: &mut Apple) {
        if check_collision(&self.pos, &apple.pos, TILE_SIZE - APPLE_SIZE) {
            apple.consumed = true;
            self.grow();
            self.score();
        }
    }

}

fn check_collision(rect1_pos: &Position, rect2_pos: &Position, size: f32) -> bool {
    if rect1_pos.x - size < rect2_pos.x && rect1_pos.y - size < rect2_pos.y
       && rect1_pos.x + size > rect2_pos.x && rect1_pos.y + size > rect2_pos.y {
        true 
    } else {
        false
    }

}


#[macroquad::main("Snake game")]
async fn main() {
    let mut snake: Snake = Snake::init(BLUE);
    let mut apples: Vec<Apple> = Vec::new();

    loop {
        clear_background(GREEN);

        draw_text(snake.score.to_string(), TILE_SIZE, TILE_SIZE, TEXT_SIZE, BLACK);

        let delta: f32 = get_frame_time();
        let random_apple_x: f32 = rand::gen_range(TILE_SIZE, screen_width() - TILE_SIZE);
        let random_apple_y: f32 = rand::gen_range(TILE_SIZE, screen_height() - TILE_SIZE);
        
        let apple = Apple::init(Position { x: random_apple_x, y: random_apple_y });

        if apples.len() < 5 {
            apples.push(apple);
        }

        for apple in apples.iter_mut() {
            snake.ate_apple(apple);

            if !apple.consumed {
                apple.draw_apple();
            }
        }

        apples = apples.into_iter().filter(|apples|  !apples.consumed).collect();

        snake.draw_snake();

        snake.mv(delta);

        snake.check_bounderies();

        if snake.check_body_collision() {
            println!("collide");
        }

        next_frame().await
    }
}