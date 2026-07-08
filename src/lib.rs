use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::CanvasRenderingContext2d;
use web_sys::{Request, RequestInit, RequestMode, Response};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LevelSet {
    pub classic: Vec<String>,
    pub action: Vec<String>,
    pub cyber: Vec<String>,
}

// Sound triggering helper
fn play_sound(sound_name: &str) {
    if let Some(window) = web_sys::window() {
        if let Ok(func) =
            js_sys::Reflect::get(&window, &wasm_bindgen::JsValue::from_str("playGameSound"))
        {
            if func.is_function() {
                let this = wasm_bindgen::JsValue::NULL;
                let arg = wasm_bindgen::JsValue::from_str(sound_name);
                let args = js_sys::Array::of1(&arg);
                let _ = js_sys::Reflect::apply(&func.into(), &this, &args);
            }
        }
    }
}

// Random float between 0.0 and 1.0 using JS Math.random
fn random_float() -> f64 {
    js_sys::Math::random()
}

// Custom round_rect path drawing to support rounded borders everywhere
fn draw_round_rect(ctx: &CanvasRenderingContext2d, x: f64, y: f64, w: f64, h: f64, r: f64) {
    ctx.begin_path();
    ctx.move_to(x + r, y);
    ctx.line_to(x + w - r, y);
    ctx.quadratic_curve_to(x + w, y, x + w, y + r);
    ctx.line_to(x + w, y + h - r);
    ctx.quadratic_curve_to(x + w, y + h, x + w - r, y + h);
    ctx.line_to(x + r, y + h);
    ctx.quadratic_curve_to(x, y + h, x, y + h - r);
    ctx.line_to(x, y + r);
    ctx.quadratic_curve_to(x, y, x + r, y);
    ctx.close_path();
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GameState {
    Menu,
    Playing,
    LevelComplete,
    GameOver,
    GameWon,
    Paused,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BrickType {
    Normal,
    TwoHit,
    Hard,        // 3 hits
    Exploding,   // blows up neighboring bricks
    Unbreakable, // metallic, indestructible except by fireball
    Invisible,   // hidden until first hit, then normal
}

#[derive(Clone, Debug)]
pub struct Brick {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub brick_type: BrickType,
    pub health: i32,
    pub max_health: i32,
    pub color_hue: f64, // hue angle for styling
    pub active: bool,
    pub visible: bool,
}

#[derive(Clone, Debug)]
pub struct Ball {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub radius: f64,
    pub speed: f64,
    pub attached: bool,
    pub attach_offset_x: f64,
    pub fireball: bool,
    pub through_ball: bool,
}

#[derive(Clone, Debug)]
pub struct PowerUp {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub letter: char,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct Laser {
    pub x: f64,
    pub y: f64,
    pub vy: f64,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub size: f64,
    pub color: String,
    pub life: f64,
    pub max_life: f64,
}

#[derive(Clone, Debug)]
pub struct Paddle {
    pub x: f64,
    pub y: f64,
    pub base_width: f64,
    pub height: f64,
    pub width_multiplier: f64,
    pub sticky: bool,
    pub laser: bool,
    pub laser_cooldown: f64,
}

impl Paddle {
    pub fn width(&self) -> f64 {
        self.base_width * self.width_multiplier
    }
}

#[wasm_bindgen]
pub struct RustGame {
    canvas_width: f64,
    canvas_height: f64,

    // Core game components
    paddle: Paddle,
    balls: Vec<Ball>,
    bricks: Vec<Brick>,
    powerups: Vec<PowerUp>,
    lasers: Vec<Laser>,
    particles: Vec<Particle>,

    // Game info
    board_set: i32, // 0: Classic, 1: Action, 2: Cyber
    level: i32,
    score: i32,
    lives: i32,
    state: GameState,
    power_shield: bool,

    // Background scroll
    bg_scroll_y: f64,
    active_powerups_list: Vec<String>,
    level_set: Option<LevelSet>,
}

#[wasm_bindgen]
impl RustGame {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas_width: f64, canvas_height: f64) -> RustGame {
        RustGame {
            canvas_width,
            canvas_height,
            paddle: Paddle {
                x: (canvas_width - 100.0) / 2.0,
                y: canvas_height - 50.0,
                base_width: 100.0,
                height: 16.0,
                width_multiplier: 1.0,
                sticky: false,
                laser: false,
                laser_cooldown: 0.0,
            },
            balls: Vec::new(),
            bricks: Vec::new(),
            powerups: Vec::new(),
            lasers: Vec::new(),
            particles: Vec::new(),
            board_set: 0,
            level: 1,
            score: 0,
            lives: 3,
            state: GameState::Menu,
            power_shield: false,
            bg_scroll_y: 0.0,
            active_powerups_list: Vec::new(),
            level_set: None,
        }
    }

    pub async fn init_levels(&mut self) -> Result<(), JsValue> {
        let window = web_sys::window().ok_or_else(|| JsValue::from_str("no window"))?;
        let opts = RequestInit::new();
        opts.set_method("GET");
        opts.set_mode(RequestMode::Cors);

        let request = Request::new_with_str_and_init("levels.json", &opts)?;
        let resp_value = JsFuture::from(window.fetch_with_request(&request)).await?;
        let resp: Response = resp_value.dyn_into()?;

        if !resp.ok() {
            return Err(JsValue::from_str(&format!(
                "failed to fetch levels: {}",
                resp.status()
            )));
        }

        let json_value = JsFuture::from(resp.json()?).await?;
        let level_set: LevelSet = serde_wasm_bindgen::from_value(json_value)?;
        self.level_set = Some(level_set);
        Ok(())
    }

    pub fn toggle_pause(&mut self) {
        if self.state == GameState::Playing {
            self.state = GameState::Paused;
        } else if self.state == GameState::Paused {
            self.state = GameState::Playing;
        }
    }

    pub fn start_game(&mut self, board_set: i32) {
        self.board_set = board_set;
        self.level = 1;
        self.score = 0;
        self.lives = 3;
        self.state = GameState::Playing;
        self.power_shield = false;
        self.powerups.clear();
        self.lasers.clear();
        self.particles.clear();
        self.active_powerups_list.clear();
        self.reset_paddle();
        self.load_level();
        self.spawn_initial_ball();
        play_sound("level_complete"); // plays entry fanfare
    }

    pub fn next_level(&mut self) {
        self.level += 1;
        // Check if won game (100 levels per pack)
        if self.level > 100 {
            self.state = GameState::GameWon;
            play_sound("level_complete"); // plays fanfare
            return;
        }

        self.state = GameState::Playing;
        self.powerups.clear();
        self.lasers.clear();
        self.particles.clear();
        self.reset_paddle();
        self.load_level();
        self.spawn_initial_ball();
    }

    pub fn get_score(&self) -> i32 {
        self.score
    }

    pub fn get_lives(&self) -> i32 {
        self.lives
    }

    pub fn get_level(&self) -> i32 {
        self.level
    }

    pub fn get_state(&self) -> String {
        match self.state {
            GameState::Menu => "menu".to_string(),
            GameState::Playing => "playing".to_string(),
            GameState::LevelComplete => "complete".to_string(),
            GameState::GameOver => "gameover".to_string(),
            GameState::GameWon => "won".to_string(),
            GameState::Paused => "paused".to_string(),
        }
    }

    pub fn get_active_powerups(&self) -> String {
        self.active_powerups_list.join(", ")
    }

    pub fn get_paddle_x(&self) -> f64 {
        self.paddle.x
    }

    pub fn get_paddle_width(&self) -> f64 {
        self.paddle.width()
    }

    pub fn set_state_to_menu(&mut self) {
        self.state = GameState::Menu;
    }

    // Main update method, runs 60fps. Keys passed as comma-separated str
    pub fn update(&mut self, dt: f64, keys_str: &str, mouse_x: f64, mouse_clicked: bool) -> String {
        if self.state != GameState::Playing {
            if self.state != GameState::Paused {
                self.update_only_particles(dt);
            }
            return "".to_string();
        }

        let keys: Vec<&str> = keys_str.split(',').filter(|k| !k.is_empty()).collect();

        // Sub-stepping for stable physics
        let sub_steps = 3;
        let step_dt = dt / (sub_steps as f64);

        for _ in 0..sub_steps {
            self.update_physics(step_dt, &keys, mouse_x, mouse_clicked);
        }

        // General non-physics updates (cooldowns, lists, scroll)
        if self.paddle.laser_cooldown > 0.0 {
            self.paddle.laser_cooldown -= dt;
        }

        self.bg_scroll_y = (self.bg_scroll_y + dt * 15.0) % 80.0;

        // Rebuild active powerups HUD list
        self.active_powerups_list.clear();
        if self.paddle.width_multiplier > 1.0 {
            self.active_powerups_list
                .push("Widen Paddle [W]".to_string());
        }
        if self.paddle.width_multiplier < 1.0 {
            self.active_powerups_list
                .push("Shrink Paddle [S]".to_string());
        }
        if self.paddle.sticky {
            self.active_powerups_list
                .push("Sticky Paddle [C]".to_string());
        }
        if self.paddle.laser {
            self.active_powerups_list
                .push("Laser Cannon [L]".to_string());
        }
        if self.power_shield {
            self.active_powerups_list
                .push("Shield Active [P]".to_string());
        }
        if self.balls.iter().any(|b| b.fireball) {
            self.active_powerups_list.push("FIREBALL [F]".to_string());
        }
        if self.balls.iter().any(|b| b.through_ball) {
            self.active_powerups_list
                .push("Through Ball [T]".to_string());
        }

        // Check level complete
        let breakable_left = self
            .bricks
            .iter()
            .any(|b| b.active && b.brick_type != BrickType::Unbreakable);
        if !breakable_left {
            self.level_complete();
        }

        "".to_string()
    }

    pub fn draw(&self, ctx: &CanvasRenderingContext2d) {
        // Clear canvas
        ctx.clear_rect(0.0, 0.0, self.canvas_width, self.canvas_height);

        // Draw cyber background
        self.draw_cyber_background(ctx);

        if self.state == GameState::Menu {
            self.draw_menu_screen(ctx);
            return;
        }

        // Draw shield if active
        if self.power_shield {
            ctx.save();
            ctx.set_stroke_style_str("#00d2ff");
            ctx.set_line_width(4.0);
            ctx.set_shadow_blur(12.0);
            ctx.set_shadow_color("#00d2ff");
            ctx.begin_path();
            ctx.move_to(0.0, self.canvas_height - 10.0);
            ctx.line_to(self.canvas_width, self.canvas_height - 10.0);
            ctx.stroke();
            ctx.restore();
        }

        // Draw bricks
        for brick in &self.bricks {
            if brick.active && brick.visible {
                self.draw_metallic_brick(ctx, brick);
            }
        }

        // Draw lasers
        for laser in &self.lasers {
            if laser.active {
                ctx.save();
                ctx.set_fill_style_str("#ff0033");
                ctx.set_shadow_blur(8.0);
                ctx.set_shadow_color("#ff0033");
                ctx.fill_rect(laser.x - 2.0, laser.y - 12.0, 4.0, 12.0);
                // core
                ctx.set_fill_style_str("#ffffff");
                ctx.fill_rect(laser.x - 0.7, laser.y - 10.0, 1.4, 10.0);
                ctx.restore();
            }
        }

        // Draw particles
        for p in &self.particles {
            if p.life > 0.0 {
                let alpha = p.life / p.max_life;
                ctx.save();
                ctx.set_global_alpha(alpha);
                ctx.set_fill_style_str(&p.color);
                ctx.begin_path();
                let _ = ctx.arc(p.x, p.y, p.size, 0.0, std::f64::consts::PI * 2.0);
                ctx.fill();
                ctx.restore();
            }
        }

        // Draw powerups
        for pu in &self.powerups {
            if pu.active {
                self.draw_powerup_pill(ctx, pu);
            }
        }

        // Draw paddle
        self.draw_glowing_paddle(ctx);

        // Draw balls
        for ball in &self.balls {
            self.draw_glossy_ball(ctx, ball);
        }

        // Draw HUD overlay screens depending on game states
        if self.state == GameState::LevelComplete {
            self.draw_level_complete_overlay(ctx);
        } else if self.state == GameState::GameOver {
            self.draw_game_over_overlay(ctx);
        } else if self.state == GameState::GameWon {
            self.draw_game_won_overlay(ctx);
        } else if self.state == GameState::Paused {
            self.draw_paused_overlay(ctx);
        }
    }
}

// Internal Helper Methods
impl RustGame {
    fn spawn_initial_ball(&mut self) {
        self.balls.clear();
        self.balls.push(Ball {
            x: self.paddle.x + self.paddle.width() / 2.0,
            y: self.paddle.y - 10.0,
            vx: 0.0,
            vy: 0.0,
            radius: 8.0,
            speed: 360.0, // pixels per second
            attached: true,
            attach_offset_x: self.paddle.width() / 2.0,
            fireball: false,
            through_ball: false,
        });
    }

    fn reset_paddle(&mut self) {
        self.paddle.width_multiplier = 1.0;
        self.paddle.sticky = false;
        self.paddle.laser = false;
        self.paddle.laser_cooldown = 0.0;
    }

    fn update_only_particles(&mut self, dt: f64) {
        // Slow stars drifting in background
        if random_float() < 0.03 {
            self.particles.push(Particle {
                x: random_float() * self.canvas_width,
                y: 0.0,
                vx: 0.0,
                vy: 30.0 + random_float() * 30.0,
                size: 1.0 + random_float() * 1.5,
                color: "#7b2cbf".to_string(),
                life: 15.0,
                max_life: 15.0,
            });
        }

        for p in &mut self.particles {
            if p.life > 0.0 {
                p.x += p.vx * dt;
                p.y += p.vy * dt;
                p.life -= dt;
            }
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    fn update_physics(&mut self, dt: f64, keys: &[&str], mouse_x: f64, mouse_clicked: bool) {
        // 1. Move paddle (smooth following mouse or keys)
        let mut target_x = mouse_x - self.paddle.width() / 2.0;
        if keys.contains(&"ArrowLeft") {
            target_x = self.paddle.x - 350.0 * dt;
        } else if keys.contains(&"ArrowRight") {
            target_x = self.paddle.x + 350.0 * dt;
        }

        // Clamp paddle to screen boundaries
        if target_x < 0.0 {
            target_x = 0.0;
        }
        let max_x = self.canvas_width - self.paddle.width();
        if target_x > max_x {
            target_x = max_x;
        }
        self.paddle.x = target_x;

        // Space or click to release balls or fire lasers
        let trigger_action = keys.contains(&" ") || keys.contains(&"Space") || mouse_clicked;

        if trigger_action {
            // Launch attached balls
            let mut launched_any = false;
            for ball in &mut self.balls {
                if ball.attached {
                    ball.attached = false;
                    // launch slightly to the right or left of center
                    let rel_pos = (ball.attach_offset_x / self.paddle.width()) - 0.5; // -0.5 to 0.5
                    let angle = rel_pos * (std::f64::consts::PI / 4.0); // max 45 degrees
                    ball.vx = ball.speed * angle.sin();
                    ball.vy = -ball.speed * angle.cos();
                    launched_any = true;
                }
            }
            if launched_any {
                play_sound("paddle_bounce");
            }

            // Shoot lasers if active and cooled down
            if self.paddle.laser && self.paddle.laser_cooldown <= 0.0 {
                self.lasers.push(Laser {
                    x: self.paddle.x + 8.0,
                    y: self.paddle.y,
                    vy: -550.0,
                    active: true,
                });
                self.lasers.push(Laser {
                    x: self.paddle.x + self.paddle.width() - 8.0,
                    y: self.paddle.y,
                    vy: -550.0,
                    active: true,
                });
                self.paddle.laser_cooldown = 0.35; // shoot every 350ms
                play_sound("laser_shoot");
            }
        }

        // 2. Move lasers and check brick collision (using index to avoid borrow checker errors)
        for i in 0..self.lasers.len() {
            if !self.lasers[i].active {
                continue;
            }
            self.lasers[i].y += self.lasers[i].vy * dt;

            // check offscreen
            if self.lasers[i].y < 0.0 {
                self.lasers[i].active = false;
                continue;
            }

            let lx = self.lasers[i].x;
            let ly = self.lasers[i].y;
            let mut hit_idx = None;
            for (j, brick) in self.bricks.iter().enumerate() {
                if brick.active
                    && brick.visible
                    && lx >= brick.x
                    && lx <= brick.x + brick.width
                    && ly >= brick.y
                    && ly <= brick.y + brick.height
                {
                    hit_idx = Some(j);
                    break;
                }
            }

            if let Some(j) = hit_idx {
                self.lasers[i].active = false;
                self.hit_brick(j, false, false);
            }
        }
        self.lasers.retain(|l| l.active);

        // 3. Move and update powerups (storing catches first to avoid borrow mutations)
        let mut caught = Vec::new();
        for pu in &mut self.powerups {
            if pu.active {
                pu.y += 130.0 * dt; // fall speed

                // check offscreen
                if pu.y > self.canvas_height {
                    pu.active = false;
                    continue;
                }

                // check paddle catch
                if pu.y + pu.height >= self.paddle.y
                    && pu.y <= self.paddle.y + self.paddle.height
                    && pu.x + pu.width >= self.paddle.x
                    && pu.x <= self.paddle.x + self.paddle.width()
                {
                    pu.active = false;
                    caught.push(pu.letter);
                }
            }
        }
        self.powerups.retain(|pu| pu.active);

        for letter in caught {
            self.apply_powerup(letter);
        }

        // 4. Move balls, handle bouncing & collisions (separating reads from self.hit_brick mutations)
        let mut lose_life = false;
        let mut active_balls = self.balls.clone();

        for ball in &mut active_balls {
            if ball.attached {
                ball.x = self.paddle.x + ball.attach_offset_x;
                ball.y = self.paddle.y - ball.radius;
                continue;
            }

            // Move ball
            ball.x += ball.vx * dt;
            ball.y += ball.vy * dt;

            // Spawn tail particles for fireball / through ball
            if ball.fireball && random_float() < 0.3 {
                self.particles.push(Particle {
                    x: ball.x + (random_float() - 0.5) * 6.0,
                    y: ball.y + (random_float() - 0.5) * 6.0,
                    vx: -ball.vx * 0.2 + (random_float() - 0.5) * 20.0,
                    vy: -ball.vy * 0.2 + (random_float() - 0.5) * 20.0,
                    size: 2.0 + random_float() * 3.0,
                    color: if random_float() < 0.6 {
                        "#ff5e00".to_string()
                    } else {
                        "#ffb700".to_string()
                    },
                    life: 0.3,
                    max_life: 0.3,
                });
            } else if ball.through_ball && random_float() < 0.3 {
                self.particles.push(Particle {
                    x: ball.x,
                    y: ball.y,
                    vx: -ball.vx * 0.1,
                    vy: -ball.vy * 0.1,
                    size: 2.0,
                    color: "#00f0ff".to_string(),
                    life: 0.25,
                    max_life: 0.25,
                });
            }

            // Collision with left/right walls
            if ball.x - ball.radius < 0.0 {
                ball.x = ball.radius;
                ball.vx = -ball.vx;
                play_sound("hit_normal");
            } else if ball.x + ball.radius > self.canvas_width {
                ball.x = self.canvas_width - ball.radius;
                ball.vx = -ball.vx;
                play_sound("hit_normal");
            }

            // Collision with top wall
            if ball.y - ball.radius < 0.0 {
                ball.y = ball.radius;
                ball.vy = -ball.vy;
                play_sound("hit_normal");
            }

            // Collision with shield at the bottom
            if self.power_shield && ball.y + ball.radius >= self.canvas_height - 10.0 {
                ball.y = self.canvas_height - 10.0 - ball.radius;
                ball.vy = -ball.vy.abs(); // bounce upwards
                self.power_shield = false; // consume shield
                play_sound("hit_hard");

                // Spawn glowing shield sparks
                for _ in 0..15 {
                    self.particles.push(Particle {
                        x: ball.x,
                        y: self.canvas_height - 10.0,
                        vx: (random_float() - 0.5) * 150.0,
                        vy: -50.0 - random_float() * 100.0,
                        size: 2.0 + random_float() * 2.0,
                        color: "#00d2ff".to_string(),
                        life: 0.6,
                        max_life: 0.6,
                    });
                }
            }

            // Collision with bottom boundary (death of ball)
            if ball.y - ball.radius > self.canvas_height {
                // marked for removal in retention step below
                continue;
            }

            // Collision with paddle
            if ball.vy > 0.0 && // only collides when falling
               ball.y + ball.radius >= self.paddle.y && ball.y - ball.radius <= self.paddle.y + self.paddle.height &&
               ball.x + ball.radius >= self.paddle.x && ball.x - ball.radius <= self.paddle.x + self.paddle.width()
            {
                if self.paddle.sticky {
                    ball.attached = true;
                    ball.attach_offset_x = ball.x - self.paddle.x;
                    ball.vx = 0.0;
                    ball.vy = 0.0;
                    play_sound("powerup_catch");
                } else {
                    // Compute reflection angle
                    let center_x = self.paddle.x + self.paddle.width() / 2.0;
                    let rel_x = (ball.x - center_x) / (self.paddle.width() / 2.0); // -1.0 to 1.0
                    let clamped_rel_x = rel_x.clamp(-1.0, 1.0);
                    let angle = clamped_rel_x * (std::f64::consts::PI / 3.0); // max 60 deg

                    ball.vx = ball.speed * angle.sin();
                    ball.vy = -ball.speed * angle.cos();
                    ball.y = self.paddle.y - ball.radius; // push out
                    play_sound("paddle_bounce");
                }
            }

            // Collision with bricks (find match first to avoid borrow conflicts)
            let mut hit_brick_idx = None;
            let mut closest_x = 0.0;
            let mut closest_y = 0.0;

            for (idx, brick) in self.bricks.iter().enumerate() {
                if !brick.active {
                    continue;
                }

                // Check distance to AABB
                let cx = ball.x.clamp(brick.x, brick.x + brick.width);
                let cy = ball.y.clamp(brick.y, brick.y + brick.height);

                let dist_x = ball.x - cx;
                let dist_y = ball.y - cy;
                let ds = dist_x * dist_x + dist_y * dist_y;

                if ds < ball.radius * ball.radius {
                    hit_brick_idx = Some(idx);
                    closest_x = cx;
                    closest_y = cy;
                    break;
                }
            }

            if let Some(idx) = hit_brick_idx {
                let is_unbreakable = self.bricks[idx].brick_type == BrickType::Unbreakable;
                let passes_through = ball.through_ball && !is_unbreakable;

                // Bounce logic unless throughball breaks and passes through
                if !passes_through {
                    let dist_x = ball.x - closest_x;
                    let dist_y = ball.y - closest_y;
                    let overlap_x = ball.radius - dist_x.abs();
                    let overlap_y = ball.radius - dist_y.abs();

                    if overlap_x < overlap_y {
                        // Hit from side
                        ball.vx = if dist_x > 0.0 {
                            ball.vx.abs()
                        } else {
                            -ball.vx.abs()
                        };
                        ball.x += if dist_x > 0.0 { overlap_x } else { -overlap_x };
                    } else {
                        // Hit from top/bottom
                        ball.vy = if dist_y > 0.0 {
                            ball.vy.abs()
                        } else {
                            -ball.vy.abs()
                        };
                        ball.y += if dist_y > 0.0 { overlap_y } else { -overlap_y };
                    }
                }

                self.hit_brick(idx, ball.fireball, ball.through_ball);
            }
        }

        // Apply updated ball physics
        self.balls = active_balls
            .into_iter()
            .filter(|b| b.y - b.radius <= self.canvas_height)
            .collect();

        // If all balls are lost, lose a life
        if self.balls.is_empty() {
            lose_life = true;
        }

        if lose_life {
            self.lives -= 1;
            self.reset_paddle();
            play_sound("powerup_death");
            if self.lives <= 0 {
                self.state = GameState::GameOver;
                play_sound("game_over");
            } else {
                self.spawn_initial_ball();
            }
        }

        // 5. Update particle effects
        for p in &mut self.particles {
            if p.life > 0.0 {
                p.x += p.vx * dt;
                p.y += p.vy * dt;
                p.life -= dt;
            }
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    fn hit_brick(&mut self, idx: usize, is_fireball: bool, is_through_ball: bool) {
        if idx >= self.bricks.len() || !self.bricks[idx].active {
            return;
        }

        if !self.bricks[idx].visible {
            self.bricks[idx].visible = true;
            play_sound("hit_hard"); // metallic sound for invisible reveal
            return;
        }

        let brick_type = self.bricks[idx].brick_type;
        let cx = self.bricks[idx].x + self.bricks[idx].width / 2.0;
        let cy = self.bricks[idx].y + self.bricks[idx].height / 2.0;

        // Unbreakable brick logic
        if brick_type == BrickType::Unbreakable {
            if is_fireball {
                self.bricks[idx].active = false;
                self.score += 150;
                self.spawn_brick_particles(idx);
                play_sound("hit_explode");
                // Fireball explosion also damages adjacent bricks
                self.trigger_brick_explosion(cx, cy);
            } else {
                play_sound("hit_unbreakable");
            }
            return;
        }

        // Check if it's instantly destroyed (either by Fireball, Through Ball, or normal damage reduction to 0)
        let should_destroy = is_fireball || is_through_ball;

        if should_destroy {
            self.bricks[idx].active = false;
            let score_add = match brick_type {
                BrickType::Normal => 50,
                BrickType::TwoHit => 100,
                BrickType::Hard => 200,
                BrickType::Exploding => 150,
                BrickType::Invisible => 100,
                BrickType::Unbreakable => 0,
            };
            self.score += score_add;
            self.spawn_brick_particles(idx);

            if is_fireball || brick_type == BrickType::Exploding {
                play_sound("hit_explode");
                self.trigger_brick_explosion(cx, cy);
            } else {
                play_sound("hit_normal");
            }

            // Try to spawn powerup (18% chance)
            if random_float() < 0.18 {
                self.spawn_powerup(cx, cy);
            }
        } else {
            // Normal damage
            self.bricks[idx].health -= 1;
            let hp = self.bricks[idx].health;

            if hp <= 0 {
                self.bricks[idx].active = false;
                let score_add = match brick_type {
                    BrickType::Normal => 50,
                    BrickType::TwoHit => 100,
                    BrickType::Hard => 200,
                    BrickType::Exploding => 150,
                    BrickType::Invisible => 100,
                    BrickType::Unbreakable => 0,
                };
                self.score += score_add;
                self.spawn_brick_particles(idx);

                if brick_type == BrickType::Exploding {
                    play_sound("hit_explode");
                    self.trigger_brick_explosion(cx, cy);
                } else {
                    play_sound("hit_normal");
                }

                // Try to spawn powerup (18% chance)
                if random_float() < 0.18 {
                    self.spawn_powerup(cx, cy);
                }
            } else {
                // Did not break yet
                play_sound("hit_hard");
                // Change visual hue slightly on hit to indicate crack / damage
                self.bricks[idx].color_hue = (self.bricks[idx].color_hue + 40.0) % 360.0;
            }
        }
    }

    fn trigger_brick_explosion(&mut self, cx: f64, cy: f64) {
        // Blast radius for exploding bricks: adjacent bricks
        // We find all bricks within 60 pixels of (cx, cy)
        let blast_radius = 70.0;

        // Temporarily collect indices to avoid borrow checker issues
        let mut to_damage = Vec::new();
        for (i, b) in self.bricks.iter().enumerate() {
            if b.active && b.visible {
                let bcx = b.x + b.width / 2.0;
                let bcy = b.y + b.height / 2.0;
                let dx = bcx - cx;
                let dy = bcy - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= blast_radius {
                    to_damage.push(i);
                }
            }
        }

        // Apply explosion damage to targets by index (no double borrow of self)
        for idx in to_damage {
            if idx >= self.bricks.len() || !self.bricks[idx].active {
                continue;
            }
            let brick_type = self.bricks[idx].brick_type;

            // Exploding bricks in blast radius will chain explode
            if brick_type == BrickType::Exploding {
                self.bricks[idx].health = 0;
                self.bricks[idx].active = false;
                self.score += 150;
                self.spawn_brick_particles(idx);

                let n_cx = self.bricks[idx].x + self.bricks[idx].width / 2.0;
                let n_cy = self.bricks[idx].y + self.bricks[idx].height / 2.0;
                self.spawn_blast_shockwave(n_cx, n_cy);
            } else if brick_type != BrickType::Unbreakable {
                self.bricks[idx].health = 0;
                self.bricks[idx].active = false;
                self.score += 100;
                self.spawn_brick_particles(idx);
            }
        }

        self.spawn_blast_shockwave(cx, cy);
    }

    fn spawn_blast_shockwave(&mut self, cx: f64, cy: f64) {
        for _ in 0..25 {
            let angle = random_float() * std::f64::consts::PI * 2.0;
            let speed = 50.0 + random_float() * 200.0;
            self.particles.push(Particle {
                x: cx,
                y: cy,
                vx: speed * angle.sin(),
                vy: speed * angle.cos(),
                size: 3.0 + random_float() * 4.0,
                color: if random_float() < 0.7 {
                    "#ff0000".to_string()
                } else {
                    "#ffea00".to_string()
                },
                life: 0.5 + random_float() * 0.4,
                max_life: 0.9,
            });
        }
    }

    fn spawn_brick_particles(&mut self, idx: usize) {
        if idx >= self.bricks.len() {
            return;
        }

        let colors = match self.bricks[idx].brick_type {
            BrickType::Unbreakable => vec!["#7f8c8d", "#bdc3c7", "#95a5a6"],
            BrickType::Exploding => vec!["#f1c40f", "#e67e22", "#d35400"],
            BrickType::Invisible => vec!["#2ecc71", "#27ae60", "#a3e4d7"],
            _ => vec!["#3498db", "#9b59b6", "#e74c3c", "#1abc9c"],
        };

        let cx = self.bricks[idx].x + self.bricks[idx].width / 2.0;
        let cy = self.bricks[idx].y + self.bricks[idx].height / 2.0;

        for _ in 0..12 {
            let vx = (random_float() - 0.5) * 160.0;
            let vy = (random_float() - 0.5) * 160.0;
            let size = 2.0 + random_float() * 3.0;
            let color_idx = (random_float() * (colors.len() as f64)) as usize;
            let color = colors[color_idx].to_string();

            self.particles.push(Particle {
                x: cx,
                y: cy,
                vx,
                vy,
                size,
                color,
                life: 0.4 + random_float() * 0.4,
                max_life: 0.8,
            });
        }
    }

    fn spawn_powerup(&mut self, x: f64, y: f64) {
        // Weighted powerup selection
        let r = random_float();
        let letter = if r < 0.15 {
            'W' // Widen Paddle
        } else if r < 0.25 {
            'S' // Shrink Paddle
        } else if r < 0.40 {
            'C' // Catch ball (Sticky)
        } else if r < 0.55 {
            'M' // Multi-ball
        } else if r < 0.67 {
            'L' // Laser Paddle
        } else if r < 0.77 {
            'F' // Fireball
        } else if r < 0.87 {
            'T' // Through Ball
        } else if r < 0.94 {
            'P' // Power Shield
        } else if r < 0.98 {
            'E' // Extra Life
        } else {
            'D' // Death (dangerous!)
        };

        self.powerups.push(PowerUp {
            x: x - 12.0,
            y: y - 10.0,
            width: 24.0,
            height: 20.0,
            letter,
            active: true,
        });

        play_sound("powerup_spawn");
    }

    fn apply_powerup(&mut self, letter: char) {
        match letter {
            'W' => {
                self.paddle.width_multiplier = (self.paddle.width_multiplier + 0.25).min(2.25);
                play_sound("powerup_catch");
            }
            'S' => {
                self.paddle.width_multiplier = (self.paddle.width_multiplier - 0.25).max(0.5);
                play_sound("hit_unbreakable"); // sad thud for shrink
            }
            'C' => {
                self.paddle.sticky = true;
                play_sound("powerup_catch");
            }
            'M' => {
                let mut new_balls = Vec::new();
                if let Some(b) = self.balls.first() {
                    // Spawn 2 new balls starting from the first ball
                    let speed = b.speed;
                    let angle1 = -15.0f64.to_radians();
                    let vx1 = b.vx * angle1.cos() - b.vy * angle1.sin();
                    let vy1 = b.vx * angle1.sin() + b.vy * angle1.cos();

                    let angle2 = 15.0f64.to_radians();
                    let vx2 = b.vx * angle2.cos() - b.vy * angle2.sin();
                    let vy2 = b.vx * angle2.sin() + b.vy * angle2.cos();

                    new_balls.push(Ball {
                        x: b.x,
                        y: b.y,
                        vx: if b.attached { 120.0 } else { vx1 },
                        vy: if b.attached { -300.0 } else { vy1 },
                        radius: b.radius,
                        speed,
                        attached: false,
                        attach_offset_x: 0.0,
                        fireball: b.fireball,
                        through_ball: b.through_ball,
                    });

                    new_balls.push(Ball {
                        x: b.x,
                        y: b.y,
                        vx: if b.attached { -120.0 } else { vx2 },
                        vy: if b.attached { -300.0 } else { vy2 },
                        radius: b.radius,
                        speed,
                        attached: false,
                        attach_offset_x: 0.0,
                        fireball: b.fireball,
                        through_ball: b.through_ball,
                    });
                } else {
                    let speed = 350.0;
                    let px = self.paddle.x + self.paddle.width() / 2.0;
                    let py = self.paddle.y - 10.0;
                    new_balls.push(Ball {
                        x: px,
                        y: py,
                        vx: 120.0,
                        vy: -300.0,
                        radius: 8.0,
                        speed,
                        attached: false,
                        attach_offset_x: 0.0,
                        fireball: false,
                        through_ball: false,
                    });
                    new_balls.push(Ball {
                        x: px,
                        y: py,
                        vx: -120.0,
                        vy: -300.0,
                        radius: 8.0,
                        speed,
                        attached: false,
                        attach_offset_x: 0.0,
                        fireball: false,
                        through_ball: false,
                    });
                }

                self.balls.extend(new_balls);
                play_sound("powerup_catch");
            }
            'L' => {
                self.paddle.laser = true;
                play_sound("powerup_catch");
            }
            'F' => {
                for b in &mut self.balls {
                    b.fireball = true;
                    b.through_ball = false; // exclusive
                }
                play_sound("powerup_catch");
            }
            'T' => {
                for b in &mut self.balls {
                    b.through_ball = true;
                    b.fireball = false; // exclusive
                }
                play_sound("powerup_catch");
            }
            'P' => {
                self.power_shield = true;
                play_sound("powerup_catch");
            }
            'E' => {
                self.lives += 1;
                play_sound("level_complete"); // triumphant fanfare for extra life!
            }
            'D' => {
                // Death: deletes one ball or loses life
                if self.balls.len() > 1 {
                    self.balls.pop();
                    play_sound("powerup_death");
                } else {
                    self.lives -= 1;
                    play_sound("powerup_death");
                    if self.lives <= 0 {
                        self.state = GameState::GameOver;
                        play_sound("game_over");
                    } else {
                        self.reset_paddle();
                        self.spawn_initial_ball();
                    }
                }
            }
            _ => {}
        }

        // Spawn capture fireworks
        let px = self.paddle.x + self.paddle.width() / 2.0;
        let py = self.paddle.y;
        let flash_color = match letter {
            'W' | 'C' | 'E' => "#00ff66",
            'S' | 'D' => "#ff0033",
            'M' => "#ff00ff",
            'L' => "#ffea00",
            'F' => "#ff5e00",
            'T' => "#00f0ff",
            'P' => "#00d2ff",
            _ => "#ffffff",
        };

        for _ in 0..15 {
            let vx = (random_float() - 0.5) * 200.0;
            let vy = -50.0 - random_float() * 150.0;
            self.particles.push(Particle {
                x: px,
                y: py,
                vx,
                vy,
                size: 2.0 + random_float() * 2.0,
                color: flash_color.to_string(),
                life: 0.5 + random_float() * 0.3,
                max_life: 0.8,
            });
        }
    }

    fn level_complete(&mut self) {
        self.state = GameState::LevelComplete;
        play_sound("level_complete");

        // Spawn lots of celebration particles
        for _ in 0..100 {
            let vx = (random_float() - 0.5) * 350.0;
            let vy = -100.0 - random_float() * 300.0;
            self.particles.push(Particle {
                x: self.canvas_width / 2.0,
                y: self.canvas_height / 2.0,
                vx,
                vy,
                size: 2.0 + random_float() * 3.0,
                color: format!("hsl({}, 100%, 60%)", random_float() * 360.0),
                life: 1.5 + random_float() * 1.0,
                max_life: 2.5,
            });
        }
    }

    fn load_level(&mut self) {
        self.bricks.clear();

        let cols = 10;
        let rows = 9;
        let brick_w = 54.0;
        let brick_h = 18.0;
        let padding_x = 4.0;
        let padding_y = 4.0;

        let grid_w = cols as f64 * brick_w + (cols - 1) as f64 * padding_x;
        let start_x = (self.canvas_width - grid_w) / 2.0;
        let start_y = 75.0; // below HUD

        let level_str = if let Some(ref packs) = self.level_set {
            let list = match self.board_set {
                0 => &packs.classic,
                1 => &packs.action,
                _ => &packs.cyber,
            };
            let idx = (self.level - 1) as usize;
            if idx < list.len() {
                list[idx].clone()
            } else {
                "NNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNN".to_string()
            }
        } else {
            "NNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNNN".to_string()
        };

        let level_layout: Vec<char> = level_str.chars().collect();

        for r in 0..rows {
            for c in 0..cols {
                let layout_idx = r * cols + c;
                if layout_idx >= level_layout.len() {
                    continue;
                }

                let tile_char = level_layout[layout_idx];
                if tile_char == '.' {
                    continue;
                }

                let x = start_x + c as f64 * (brick_w + padding_x);
                let y = start_y + r as f64 * (brick_h + padding_y);

                // Color hues: Red (0), Yellow (60), Green (120), Blue (220), Pink (300)
                let color_hue = match r {
                    0 | 1 => 0.0,   // Red
                    2 | 3 => 60.0,  // Yellow
                    4 | 5 => 120.0, // Green
                    6 | 7 => 220.0, // Blue
                    _ => 300.0,     // Pink
                };

                let (brick_type, health, visible) = match tile_char {
                    'N' => (BrickType::Normal, 1, true),
                    'T' => (BrickType::TwoHit, 2, true),
                    'H' => (BrickType::Hard, 3, true),
                    'E' => (BrickType::Exploding, 1, true),
                    'U' => (BrickType::Unbreakable, 1, true),
                    'I' => (BrickType::Invisible, 1, false),
                    _ => (BrickType::Normal, 1, true),
                };

                self.bricks.push(Brick {
                    x,
                    y,
                    width: brick_w,
                    height: brick_h,
                    brick_type,
                    health,
                    max_health: health,
                    color_hue,
                    active: true,
                    visible,
                });
            }
        }
    }
}

// Drawing Helper Methods
impl RustGame {
    fn draw_cyber_background(&self, ctx: &CanvasRenderingContext2d) {
        // Deep purple space gradient background (unwrap via ok())
        let bg_grad = ctx
            .create_radial_gradient(
                self.canvas_width / 2.0,
                self.canvas_height / 2.0,
                50.0,
                self.canvas_width / 2.0,
                self.canvas_height / 2.0,
                self.canvas_height * 0.8,
            )
            .ok()
            .unwrap();
        bg_grad.add_color_stop(0.0, "#0d0118").unwrap();
        bg_grad.add_color_stop(1.0, "#020005").unwrap();
        ctx.set_fill_style_canvas_gradient(&bg_grad);
        ctx.fill_rect(0.0, 0.0, self.canvas_width, self.canvas_height);

        // Draw animated scanning grid lines (scrolling down)
        ctx.save();
        ctx.set_stroke_style_str("#190c30");
        ctx.set_line_width(1.0);

        // Vertical grid lines perspective effect
        for i in 0..=12 {
            let x = (self.canvas_width / 12.0) * i as f64;
            ctx.begin_path();
            ctx.move_to(x, 0.0);
            ctx.line_to(x, self.canvas_height);
            ctx.stroke();
        }

        // Horizontal lines scrolling
        let grid_size = 40.0;
        let mut y = self.bg_scroll_y;
        while y < self.canvas_height {
            ctx.begin_path();
            ctx.move_to(0.0, y);
            ctx.line_to(self.canvas_width, y);
            ctx.stroke();
            y += grid_size;
        }
        ctx.restore();
    }

    fn draw_menu_screen(&self, ctx: &CanvasRenderingContext2d) {
        ctx.save();

        // Title logo with neon glow
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");

        // Glow shadow
        ctx.set_shadow_blur(20.0);
        ctx.set_shadow_color("#00f0ff");

        ctx.set_fill_style_str("#ffffff");
        ctx.set_font("bold 50px Outfit, Inter, sans-serif");
        let _ = ctx.fill_text("DX-BALL 2", self.canvas_width / 2.0, 160.0);

        ctx.set_shadow_color("#ff007f");
        ctx.set_fill_style_str("#ff007f");
        ctx.set_font("bold 20px Outfit, Inter, sans-serif");
        let _ = ctx.fill_text("WASM RUST EDITION", self.canvas_width / 2.0, 210.0);

        // Clear shadow
        ctx.set_shadow_blur(0.0);

        // Instructions
        ctx.set_fill_style_str("#8a8f98");
        ctx.set_font("14px Inter, sans-serif");
        let _ = ctx.fill_text(
            "CHOOSE A BOARD SET TO START PLAYING",
            self.canvas_width / 2.0,
            280.0,
        );

        // Render board pack selector buttons visually
        let button_w = 260.0;
        let button_h = 50.0;
        let start_y = 320.0;
        let spacing = 65.0;

        let packs = [
            ("Classic Pack", "#00ffcc"),
            ("Action Pack", "#ffea00"),
            ("Cyber Theme", "#ff00ff"),
        ];

        for (i, (pack_name, color)) in packs.iter().enumerate() {
            let bx = (self.canvas_width - button_w) / 2.0;
            let by = start_y + i as f64 * spacing;

            // Draw button background (returns directly, NO ok().unwrap())
            let button_grad = ctx.create_linear_gradient(bx, by, bx + button_w, by);
            button_grad.add_color_stop(0.0, "#1f1338").unwrap();
            button_grad.add_color_stop(1.0, "#0f081c").unwrap();
            ctx.set_fill_style_canvas_gradient(&button_grad);
            ctx.fill_rect(bx, by, button_w, button_h);

            // Draw glowing border
            ctx.set_stroke_style_str(color);
            ctx.set_line_width(1.5);
            ctx.stroke_rect(bx, by, button_w, button_h);

            // Text
            ctx.set_fill_style_str("#ffffff");
            ctx.set_font("bold 16px Outfit, Inter, sans-serif");
            let _ = ctx.fill_text(pack_name, self.canvas_width / 2.0, by + button_h / 2.0);
        }

        // Draw controls info box at bottom
        let box_w = 400.0;
        let box_h = 130.0;
        let box_x = (self.canvas_width - box_w) / 2.0;
        let box_y = 550.0;

        ctx.set_fill_style_str("rgba(13, 3, 29, 0.7)");
        ctx.fill_rect(box_x, box_y, box_w, box_h);
        ctx.set_stroke_style_str("#49298a");
        ctx.set_line_width(1.0);
        ctx.stroke_rect(box_x, box_y, box_w, box_h);

        ctx.set_fill_style_str("#a8b2c1");
        ctx.set_font("bold 14px Outfit, Inter, sans-serif");
        let _ = ctx.fill_text("HOW TO PLAY", self.canvas_width / 2.0, box_y + 25.0);

        ctx.set_fill_style_str("#7b889b");
        ctx.set_font("13px Inter, sans-serif");
        let _ = ctx.fill_text(
            "Mouse or Arrow Keys to move the paddle",
            self.canvas_width / 2.0,
            box_y + 55.0,
        );
        let _ = ctx.fill_text(
            "Left Click or Spacebar to release ball & shoot lasers",
            self.canvas_width / 2.0,
            box_y + 80.0,
        );
        let _ = ctx.fill_text(
            "Catch falling powerups, clear bricks to advance!",
            self.canvas_width / 2.0,
            box_y + 105.0,
        );

        ctx.restore();
    }

    fn draw_metallic_brick(&self, ctx: &CanvasRenderingContext2d, brick: &Brick) {
        ctx.save();

        let x = brick.x;
        let y = brick.y;
        let w = brick.width;
        let h = brick.height;

        // Color setup based on type & health
        let (color_light, color_dark, border_color) = match brick.brick_type {
            BrickType::Unbreakable => (
                "#a6b2c1".to_string(),
                "#4d5663".to_string(),
                "#2c313a".to_string(),
            ),
            BrickType::Exploding => (
                "#ffe100".to_string(),
                "#cc4400".to_string(),
                "#ffea00".to_string(),
            ),
            BrickType::TwoHit => {
                let hue = brick.color_hue;
                (
                    format!("hsl({}, 100%, 65%)", hue),
                    format!("hsl({}, 100%, 35%)", hue),
                    format!("hsl({}, 100%, 50%)", hue),
                )
            }
            BrickType::Hard => {
                let hue = brick.color_hue;
                (
                    format!("hsl({}, 100%, 60%)", hue),
                    format!("hsl({}, 100%, 30%)", hue),
                    format!("hsl({}, 100%, 45%)", hue),
                )
            }
            BrickType::Invisible => (
                "#58d68d".to_string(),
                "#1e8449".to_string(),
                "#2ecc71".to_string(),
            ),
            BrickType::Normal => {
                let hue = brick.color_hue;
                (
                    format!("hsl({}, 100%, 60%)", hue),
                    format!("hsl({}, 100%, 30%)", hue),
                    format!("hsl({}, 100%, 45%)", hue),
                )
            }
        };

        // Linear gradient for 3D rounded look (returns directly, NO ok().unwrap())
        let grad = ctx.create_linear_gradient(x, y, x, y + h);
        grad.add_color_stop(0.0, &color_light).unwrap();
        grad.add_color_stop(0.5, &color_light).unwrap();
        grad.add_color_stop(1.0, &color_dark).unwrap();
        ctx.set_fill_style_canvas_gradient(&grad);
        ctx.fill_rect(x, y, w, h);

        // Inner sheen / specular reflection (returns directly, NO ok().unwrap())
        let sheen = ctx.create_linear_gradient(x, y, x + w, y);
        sheen.add_color_stop(0.0, "rgba(255,255,255,0.4)").unwrap();
        sheen.add_color_stop(0.3, "rgba(255,255,255,0.1)").unwrap();
        sheen.add_color_stop(0.7, "rgba(255,255,255,0.0)").unwrap();
        sheen.add_color_stop(1.0, "rgba(0,0,0,0.2)").unwrap();
        ctx.set_fill_style_canvas_gradient(&sheen);
        ctx.fill_rect(x + 2.0, y + 2.0, w - 4.0, h / 2.0 - 1.0);

        // 3D Borders
        ctx.set_line_width(1.0);
        ctx.set_stroke_style_str(&border_color);
        ctx.stroke_rect(x, y, w, h);

        // Top/Left highlight bevel
        ctx.set_stroke_style_str("rgba(255,255,255,0.6)");
        ctx.begin_path();
        ctx.move_to(x + 1.0, y + h - 1.0);
        ctx.line_to(x + 1.0, y + 1.0);
        ctx.line_to(x + w - 1.0, y + 1.0);
        ctx.stroke();

        // Bottom/Right shadow bevel
        ctx.set_stroke_style_str("rgba(0,0,0,0.5)");
        ctx.begin_path();
        ctx.move_to(x + 1.0, y + h - 1.0);
        ctx.line_to(x + w - 1.0, y + h - 1.0);
        ctx.line_to(x + w - 1.0, y + 1.0);
        ctx.stroke();

        // Specific details per brick type
        match brick.brick_type {
            BrickType::Unbreakable => {
                ctx.set_stroke_style_str("rgba(255,255,255,0.15)");
                ctx.begin_path();
                ctx.move_to(x + 6.0, y + 4.0);
                ctx.line_to(x + w - 6.0, y + h - 4.0);
                ctx.move_to(x + w - 6.0, y + 4.0);
                ctx.line_to(x + 6.0, y + h - 4.0);
                ctx.stroke();

                ctx.set_fill_style_str("#2c313a");
                ctx.fill_rect(x + 3.0, y + 3.0, 2.0, 2.0);
                ctx.fill_rect(x + w - 5.0, y + 3.0, 2.0, 2.0);
                ctx.fill_rect(x + 3.0, y + h - 5.0, 2.0, 2.0);
                ctx.fill_rect(x + w - 5.0, y + h - 5.0, 2.0, 2.0);
            }
            BrickType::Exploding => {
                ctx.set_fill_style_str("#ffffff");
                ctx.begin_path();
                let cx = x + w / 2.0;
                let cy = y + h / 2.0;
                ctx.move_to(cx, cy - 6.0);
                ctx.line_to(cx + 2.0, cy - 2.0);
                ctx.line_to(cx + 6.0, cy);
                ctx.line_to(cx + 2.0, cy + 2.0);
                ctx.line_to(cx, cy + 6.0);
                ctx.line_to(cx - 2.0, cy + 2.0);
                ctx.line_to(cx - 6.0, cy);
                ctx.line_to(cx - 2.0, cy - 2.0);
                ctx.close_path();
                ctx.fill();
            }
            BrickType::TwoHit => {
                if brick.health == 2 {
                    ctx.set_stroke_style_str("rgba(255,255,255,0.2)");
                    ctx.begin_path();
                    ctx.move_to(x + 5.0, y + h / 2.0 - 2.0);
                    ctx.line_to(x + w - 5.0, y + h / 2.0 - 2.0);
                    ctx.move_to(x + 5.0, y + h / 2.0 + 2.0);
                    ctx.line_to(x + w - 5.0, y + h / 2.0 + 2.0);
                    ctx.stroke();
                }
            }
            BrickType::Hard => {
                if brick.health == 3 {
                    ctx.set_stroke_style_str("rgba(255,255,255,0.2)");
                    ctx.begin_path();
                    ctx.move_to(x + 5.0, y + h / 2.0);
                    ctx.line_to(x + w - 5.0, y + h / 2.0);
                    ctx.stroke();
                    ctx.stroke_rect(x + w / 2.0 - 6.0, y + 3.0, 12.0, h - 6.0);
                } else {
                    ctx.set_stroke_style_str("rgba(0,0,0,0.4)");
                    ctx.set_line_width(1.5);
                    ctx.begin_path();
                    ctx.move_to(x + 10.0, y + 3.0);
                    ctx.line_to(x + 20.0, y + h - 5.0);
                    ctx.line_to(x + w - 15.0, y + h / 2.0);
                    ctx.stroke();
                }
            }
            _ => {}
        }

        ctx.restore();
    }

    fn draw_glowing_paddle(&self, ctx: &CanvasRenderingContext2d) {
        ctx.save();

        let x = self.paddle.x;
        let y = self.paddle.y;
        let w = self.paddle.width();
        let h = self.paddle.height;

        let glow_color = if self.paddle.laser {
            "#ff0033"
        } else if self.paddle.sticky {
            "#00ff66"
        } else if self.paddle.width_multiplier > 1.0 {
            "#00d2ff"
        } else if self.paddle.width_multiplier < 1.0 {
            "#ff9900"
        } else {
            "#a832ff"
        };

        ctx.set_shadow_blur(12.0);
        ctx.set_shadow_color(glow_color);

        // Draw rounded rectangle paddle (returns directly, NO ok().unwrap())
        let paddle_grad = ctx.create_linear_gradient(x, y, x, y + h);
        paddle_grad.add_color_stop(0.0, "#ffffff").unwrap();
        paddle_grad.add_color_stop(0.4, "#a6b2c1").unwrap();
        paddle_grad.add_color_stop(1.0, "#2c313a").unwrap();
        ctx.set_fill_style_canvas_gradient(&paddle_grad);

        draw_round_rect(ctx, x, y, w, h, 6.0);
        ctx.fill();

        // Core highlight strip
        ctx.set_shadow_blur(0.0);
        let sheen = ctx.create_linear_gradient(x, y, x, y + h / 2.0);
        sheen.add_color_stop(0.0, "rgba(255,255,255,0.7)").unwrap();
        sheen.add_color_stop(1.0, "rgba(255,255,255,0.0)").unwrap();
        ctx.set_fill_style_canvas_gradient(&sheen);
        draw_round_rect(ctx, x + 2.0, y + 1.0, w - 4.0, h / 2.0 - 1.0, 4.0);
        ctx.fill();

        // If sticky, draw green charging rings in middle
        if self.paddle.sticky {
            ctx.set_stroke_style_str("#00ff66");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            let cx = x + w / 2.0;
            let cy = y + h / 2.0;
            let _ = ctx.arc(cx - 15.0, cy, 3.0, 0.0, std::f64::consts::PI * 2.0);
            let _ = ctx.arc(cx, cy, 3.0, 0.0, std::f64::consts::PI * 2.0);
            let _ = ctx.arc(cx + 15.0, cy, 3.0, 0.0, std::f64::consts::PI * 2.0);
            ctx.stroke();
        }

        // If lasers, draw turrets on left and right
        if self.paddle.laser {
            ctx.set_fill_style_str("#ff3333");
            ctx.fill_rect(x + 6.0, y - 4.0, 5.0, 4.0);
            ctx.set_fill_style_str("#ffffff");
            ctx.fill_rect(x + 7.5, y - 8.0, 2.0, 4.0);

            ctx.set_fill_style_str("#ff3333");
            ctx.fill_rect(x + w - 11.0, y - 4.0, 5.0, 4.0);
            ctx.set_fill_style_str("#ffffff");
            ctx.fill_rect(x + w - 9.5, y - 8.0, 2.0, 4.0);
        }

        // Draw side bumpercaps
        ctx.set_fill_style_str(glow_color);
        ctx.begin_path();
        let _ = ctx.arc(x + 4.0, y + h / 2.0, 3.0, 0.0, std::f64::consts::PI * 2.0);
        let _ = ctx.arc(
            x + w - 4.0,
            y + h / 2.0,
            3.0,
            0.0,
            std::f64::consts::PI * 2.0,
        );
        ctx.fill();

        ctx.restore();
    }

    fn draw_glossy_ball(&self, ctx: &CanvasRenderingContext2d, ball: &Ball) {
        ctx.save();

        let cx = ball.x;
        let cy = ball.y;
        let r = ball.radius;

        if ball.fireball {
            ctx.set_shadow_blur(15.0);
            ctx.set_shadow_color("#ff4500");

            let ball_grad = ctx
                .create_radial_gradient(cx - r * 0.3, cy - r * 0.3, r * 0.1, cx, cy, r)
                .ok()
                .unwrap();
            ball_grad.add_color_stop(0.0, "#ffffff").unwrap();
            ball_grad.add_color_stop(0.3, "#ffea00").unwrap();
            ball_grad.add_color_stop(0.8, "#ff3300").unwrap();
            ball_grad.add_color_stop(1.0, "#880000").unwrap();
            ctx.set_fill_style_canvas_gradient(&ball_grad);
        } else if ball.through_ball {
            ctx.set_shadow_blur(15.0);
            ctx.set_shadow_color("#00f0ff");

            let ball_grad = ctx
                .create_radial_gradient(cx - r * 0.3, cy - r * 0.3, r * 0.1, cx, cy, r)
                .ok()
                .unwrap();
            ball_grad.add_color_stop(0.0, "#ffffff").unwrap();
            ball_grad.add_color_stop(0.4, "#00f0ff").unwrap();
            ball_grad.add_color_stop(0.9, "#0055ff").unwrap();
            ball_grad.add_color_stop(1.0, "#000066").unwrap();
            ctx.set_fill_style_canvas_gradient(&ball_grad);
        } else {
            ctx.set_shadow_blur(4.0);
            ctx.set_shadow_color("rgba(0,0,0,0.5)");

            let ball_grad = ctx
                .create_radial_gradient(cx - r * 0.3, cy - r * 0.3, r * 0.1, cx, cy, r)
                .ok()
                .unwrap();
            ball_grad.add_color_stop(0.0, "#ffffff").unwrap();
            ball_grad.add_color_stop(0.6, "#bdc3c7").unwrap();
            ball_grad.add_color_stop(1.0, "#2c3e50").unwrap();
            ctx.set_fill_style_canvas_gradient(&ball_grad);
        }

        ctx.begin_path();
        let _ = ctx.arc(cx, cy, r, 0.0, std::f64::consts::PI * 2.0);
        ctx.fill();

        ctx.restore();
    }

    fn draw_powerup_pill(&self, ctx: &CanvasRenderingContext2d, pu: &PowerUp) {
        ctx.save();

        let x = pu.x;
        let y = pu.y;
        let w = pu.width;
        let h = pu.height;

        let (glow_color, color_light, color_dark) = match pu.letter {
            'W' | 'C' | 'E' => ("#00ff66", "#39ff14", "#008822"),
            'S' | 'D' => ("#ff0033", "#ff3333", "#990000"),
            'M' => ("#ff00ff", "#ff00ff", "#880088"),
            'L' => ("#ffea00", "#ffea00", "#998800"),
            'F' => ("#ff5e00", "#ff8c00", "#cc3300"),
            'T' => ("#00f0ff", "#00f0ff", "#007788"),
            'P' => ("#00d2ff", "#00aaff", "#004488"),
            _ => ("#ffffff", "#ffffff", "#888888"),
        };

        ctx.set_shadow_blur(10.0);
        ctx.set_shadow_color(glow_color);

        // Draw gold shell outer box (returns directly, NO ok().unwrap())
        let body_grad = ctx.create_linear_gradient(x, y, x, y + h);
        body_grad.add_color_stop(0.0, color_light).unwrap();
        body_grad.add_color_stop(1.0, color_dark).unwrap();
        ctx.set_fill_style_canvas_gradient(&body_grad);

        draw_round_rect(ctx, x, y, w, h, 4.0);
        ctx.fill();

        // Golden rim border
        ctx.set_shadow_blur(0.0);
        ctx.set_stroke_style_str("#ffffff");
        ctx.set_line_width(1.5);
        ctx.stroke_rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0);

        // Render letter centered in middle of pill
        ctx.set_fill_style_str("#ffffff");
        ctx.set_font("bold 13px Outfit, Inter, sans-serif");
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        let _ = ctx.fill_text(&pu.letter.to_string(), x + w / 2.0, y + h / 2.0);

        ctx.restore();
    }

    fn draw_level_complete_overlay(&self, ctx: &CanvasRenderingContext2d) {
        ctx.save();
        ctx.set_fill_style_str("rgba(5, 2, 13, 0.7)");
        ctx.fill_rect(0.0, 0.0, self.canvas_width, self.canvas_height);

        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");

        ctx.set_shadow_blur(15.0);
        ctx.set_shadow_color("#00ff66");
        ctx.set_fill_style_str("#ffffff");
        ctx.set_font("bold 36px Outfit, Inter, sans-serif");
        let _ = ctx.fill_text(
            "LEVEL COMPLETE",
            self.canvas_width / 2.0,
            self.canvas_height / 2.0 - 30.0,
        );

        ctx.set_shadow_blur(0.0);
        ctx.set_fill_style_str("#a8b2c1");
        ctx.set_font("16px Inter, sans-serif");
        let _ = ctx.fill_text(
            &format!("GET READY FOR LEVEL {}...", self.level + 1),
            self.canvas_width / 2.0,
            self.canvas_height / 2.0 + 20.0,
        );
        ctx.restore();
    }

    fn draw_game_over_overlay(&self, ctx: &CanvasRenderingContext2d) {
        ctx.save();
        ctx.set_fill_style_str("rgba(13, 1, 1, 0.8)");
        ctx.fill_rect(0.0, 0.0, self.canvas_width, self.canvas_height);

        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");

        ctx.set_shadow_blur(15.0);
        ctx.set_shadow_color("#ff0033");
        ctx.set_fill_style_str("#ffffff");
        ctx.set_font("bold 42px Outfit, Inter, sans-serif");
        let _ = ctx.fill_text(
            "GAME OVER",
            self.canvas_width / 2.0,
            self.canvas_height / 2.0 - 50.0,
        );

        ctx.set_shadow_blur(0.0);
        ctx.set_fill_style_str("#a8b2c1");
        ctx.set_font("18px Inter, sans-serif");
        let _ = ctx.fill_text(
            &format!("FINAL SCORE: {}", self.score),
            self.canvas_width / 2.0,
            self.canvas_height / 2.0 + 10.0,
        );

        ctx.set_fill_style_str("#ff0033");
        ctx.set_font("bold 14px Outfit, Inter, sans-serif");
        let _ = ctx.fill_text(
            "CLICK ANYWHERE TO RETURN TO MENU",
            self.canvas_width / 2.0,
            self.canvas_height / 2.0 + 60.0,
        );
        ctx.restore();
    }

    fn draw_game_won_overlay(&self, ctx: &CanvasRenderingContext2d) {
        ctx.save();
        ctx.set_fill_style_str("rgba(5, 2, 13, 0.85)");
        ctx.fill_rect(0.0, 0.0, self.canvas_width, self.canvas_height);

        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");

        ctx.set_shadow_blur(20.0);
        ctx.set_shadow_color("#ffea00");
        ctx.set_fill_style_str("#ffffff");
        ctx.set_font("bold 42px Outfit, Inter, sans-serif");
        let _ = ctx.fill_text(
            "VICTORY!",
            self.canvas_width / 2.0,
            self.canvas_height / 2.0 - 60.0,
        );

        ctx.set_shadow_blur(0.0);
        ctx.set_fill_style_str("#a8b2c1");
        ctx.set_font("20px Inter, sans-serif");
        let _ = ctx.fill_text(
            "YOU CLEARED ALL 100 LEVELS!",
            self.canvas_width / 2.0,
            self.canvas_height / 2.0 - 10.0,
        );

        ctx.set_fill_style_str("#00ffcc");
        ctx.set_font("bold 18px Outfit, Inter, sans-serif");
        let _ = ctx.fill_text(
            &format!("FINAL SCORE: {}", self.score),
            self.canvas_width / 2.0,
            self.canvas_height / 2.0 + 30.0,
        );

        ctx.set_fill_style_str("#ff007f");
        ctx.set_font("bold 14px Outfit, Inter, sans-serif");
        let _ = ctx.fill_text(
            "CLICK ANYWHERE TO RETURN TO MENU",
            self.canvas_width / 2.0,
            self.canvas_height / 2.0 + 80.0,
        );
        ctx.restore();
    }

    fn draw_paused_overlay(&self, ctx: &CanvasRenderingContext2d) {
        ctx.save();
        ctx.set_fill_style_str("rgba(5, 2, 13, 0.65)");
        ctx.fill_rect(0.0, 0.0, self.canvas_width, self.canvas_height);

        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");

        ctx.set_shadow_blur(15.0);
        ctx.set_shadow_color("#00d2ff");
        ctx.set_fill_style_str("#ffffff");
        ctx.set_font("bold 42px Outfit, Inter, sans-serif");
        let _ = ctx.fill_text(
            "PAUSED",
            self.canvas_width / 2.0,
            self.canvas_height / 2.0 - 20.0,
        );

        ctx.set_shadow_blur(0.0);
        ctx.set_fill_style_str("#a8b2c1");
        ctx.set_font("16px Inter, sans-serif");
        let _ = ctx.fill_text(
            "PRESS 'P' TO RESUME GAME",
            self.canvas_width / 2.0,
            self.canvas_height / 2.0 + 30.0,
        );
        ctx.restore();
    }
}
