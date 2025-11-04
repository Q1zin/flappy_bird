use bevy::{prelude::*, window::WindowResolution, window::PrimaryWindow};
use rand::{Rng, rngs::ThreadRng, rng};
fn main() {
    App::new()
    .add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: String::from("Flappy Bird"),
                    position: WindowPosition::Centered(MonitorSelection::Primary),
                    resolution: WindowResolution::new(512, 800),
                    ..Default::default()
                }),
                ..Default::default()
            })
            .set(ImagePlugin::default_nearest())
    )
    .add_systems(Startup, setup_level)
    .add_systems(Update, update_bird)
    .run();
}

const PIXEL_RATIO: f32 = 2.0;
const GRAVITY: f32 = 2000.;
const FLAP_FORCE: f32 = 500.;
const VELOCITY_TO_ROTATION_RATIO: f32 = 7.5;

const OBSTACLE_AMOUNT: i32 = 5;
const OBSTACLE_WIDTH: f32 = 32.;
const OBSTACLE_HEIGHT: f32 = 144.;
const OBSTACLE_OFFSET: f32 = 30.;
const OBSTACLE_GAP_SIZE: f32 = 15.;
const OBSTACLE_SPACING: f32 = 60.;
const OBSTACLE_SCROLL_SPEED: f32 = 150.;

#[derive(Resource)]
pub struct GameManager {
    pub pipe_image: Handle<Image>,
    pub window_dimensions: Vec2
}

#[derive(Component)]
struct Bird {
    pub velocity: f32,
}

fn setup_level(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    window_query: Query<&Window, With<PrimaryWindow>>,
) {
    let pipe_image = asset_server.load("pipe.png");
    let window = window_query.single().expect("Can't get window");
    commands.insert_resource(GameManager {
        pipe_image: pipe_image.clone(),
        window_dimensions: Vec2::new(window.width(), window.height()),
    });

    commands.spawn((
        Sprite {
            image: asset_server.load("background.png"),
            custom_size: Some(Vec2::new(512.0, 800.0)),
            ..Default::default()
        },
        Transform::from_xyz(0., 0., -1.),
    ));

    commands.spawn(Camera2d::default());
    commands.spawn((
        Sprite {
        image: asset_server.load("bird.png"),
        ..Default::default()
        },
        Transform::IDENTITY.with_scale(Vec3::splat(PIXEL_RATIO)),
        Bird { velocity: 0. }
    ));

    spawn_obstacles(
        &mut commands,
        &mut rng(),
        window.width(),
        &pipe_image
    );
}

fn update_bird(
    mut bird_query: Query<(&mut Transform, &mut Bird)>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>
) {
    if let Ok((mut transform, mut bird)) = bird_query.single_mut() {
        if keys.just_pressed(KeyCode::Space) {
            bird.velocity = FLAP_FORCE;
        }

        bird.velocity -= GRAVITY * time.delta_secs();
        transform.translation.y += bird.velocity * time.delta_secs();

        transform.rotation = Quat::from_axis_angle(
            Vec3::Z,
            f32::clamp(bird.velocity / VELOCITY_TO_ROTATION_RATIO, -90., 90.).to_radians()
        );
    }
}

#[derive(Component)]
struct Obstacle {
    pipe_direction: f32,
}

fn spawn_obstacles(
    mut command: &mut Commands,
    mut rand: &mut ThreadRng,
    window_width: f32,
    pipe_image: &Handle<Image>
) {
    for i in 0..OBSTACLE_AMOUNT {
        let y_offset = generate_offset(&mut rand);
        let x_pos = window_width / 2. + (OBSTACLE_SPACING * PIXEL_RATIO * i as f32);
        spawn_obstacle(
            &mut command,
            Vec3::X * x_pos + Vec3::Y * (y_offset - get_center_pipe_position()),
            1.,
            pipe_image,
        );
    }
}

fn spawn_obstacle(
    commands: &mut Commands,
    transition: Vec3,
    pipe_direction: f32,
    pipe_image: &Handle<Image>,
) {
    commands.spawn((
        Sprite {
            image: pipe_image.clone(),
            ..Default::default()
        },
        Transform::from_translation(transition)
            .with_scale(Vec3::new(PIXEL_RATIO, PIXEL_RATIO * -pipe_direction, PIXEL_RATIO)),
        Obstacle { pipe_direction }
    ));
}

fn get_center_pipe_position() -> f32 {
    (OBSTACLE_HEIGHT / 2. + OBSTACLE_GAP_SIZE) * PIXEL_RATIO
}

fn generate_offset(rand: &mut ThreadRng) -> f32 {
    rand.random_range(-OBSTACLE_OFFSET..OBSTACLE_OFFSET) * PIXEL_RATIO
}