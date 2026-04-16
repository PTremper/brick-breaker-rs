use macroquad::prelude::*;

fn conf() -> Conf {
    Conf {
        window_title: String::from("Brick Breaker"),
        window_width: 800,
        window_height: 600,
        window_resizable: false, // Disables user resizing
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    let init_screen_width = screen_width();
    // let init_screen_height = screen_height();

    let mut paddle = Paddle {
        x: init_screen_width / 2.0,
        y: 400.0,
        width: 100.0,
        height: 20.0,
        speed: 400.0,
    };

    let mut ball = Ball {
        x: init_screen_width / 2.0,
        y: 300.0,
        vx: 200.0,
        vy: -200.0,
        radius: 10.0,
    };

    let mut bricks = vec![];

    for i in 0..13 {
        for j in 0..3 {
            bricks.push(Brick {
                x: i as f32 * 60.0 + 20.0,
                y: j as f32 * 30.0 + 20.0,
                width: 50.0,
                height: 20.0,
                alive: true,
            });
        }
    }

    loop {
        clear_background(BLACK);

        // draw_text("Hello Brick-Breaker!", 20.0, 50.0, 30.0, WHITE);

        /*
         *
        handle paddle
        */
        // Update paddle position
        let dt = get_frame_time();

        if is_key_down(KeyCode::Left) {
            paddle.x -= paddle.speed * dt;
        }

        if is_key_down(KeyCode::Right) {
            paddle.x += paddle.speed * dt;
        }

        // Clamp paddle position to screen bounds
        if paddle.x < 0.0 {
            paddle.x = 0.0;
        }

        if paddle.x + paddle.width > screen_width() {
            paddle.x = screen_width() - paddle.width;
        }

        // Draw paddle
        draw_rectangle(paddle.x, paddle.y, paddle.width, paddle.height, WHITE);
        /*
         *
        end handle paddle
        */

        /*
         *
        handle ball
        */
        // Update ball position
        ball.x += ball.vx * dt;
        ball.y += ball.vy * dt;

        // Check for collision with paddle
        if (ball.y + ball.radius >= paddle.y)  // ball is below or at paddle top edge
            && (ball.x > paddle.x)  // ball is to the right of paddle left edge
            && (ball.x < paddle.x + paddle.width) // ball is to the left of paddle right edge
            && (ball.vy > 0.0)
        // only bounce if ball is moving downwards
        {
            ball.vy = -ball.vy; // invert vertical velocity
            ball.y = paddle.y - ball.radius; // move ball above paddle
        }

        // bounce off left wall and put ball back inside
        if ball.x - ball.radius < 0.0 {
            ball.vx = -ball.vx;
            ball.x = ball.radius;
        }

        // bounce off right wall and put ball back inside
        if ball.x + ball.radius > screen_width() {
            ball.vx = -ball.vx;
            ball.x = screen_width() - ball.radius;
        }

        // bounce off ceiling and put ball back inside
        if ball.y - ball.radius < 0.0 {
            ball.vy = -ball.vy;
            ball.y = ball.radius;
        }

        // Draw ball
        draw_circle(ball.x, ball.y, ball.radius, WHITE);
        /*
         * end handle ball
         *
         */

        /*
         *
         * handle bricks
         */
        // brick collision
        for brick in &mut bricks {
            if brick.alive
                && ball.x > brick.x
                && ball.x < brick.x + brick.width
                && ball.y > brick.y
                && ball.y < brick.y + brick.height
            {
                brick.alive = false;
                ball.vy = -ball.vy;
            }
        }

        // Draw bricks
        for brick in &bricks {
            if brick.alive {
                draw_rectangle(brick.x, brick.y, brick.width, brick.height, WHITE);
            }
        }

        // Check for game over
        if ball.y + ball.radius > screen_height() {
            // display game over message
            draw_text(
                "Game Over",
                screen_width() / 2.0,
                screen_height() / 2.0,
                32.0,
                WHITE,
            );
        }

        // Check for win
        if bricks.iter().all(|b| !b.alive) {
            // stop ball movement
            ball.vx = 0.0;
            ball.vy = 0.0;
            // display win message
            draw_text(
                "You Win!",
                screen_width() / 2.0,
                screen_height() / 2.0,
                32.0,
                WHITE,
            );
        }

        next_frame().await;
    }
}

struct Paddle {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    speed: f32,
}

struct Ball {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    radius: f32,
}

struct Brick {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    alive: bool,
}
