use bevy::{prelude::*, window::WindowResolution};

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


#[derive(Component)]
struct Bird {
    pub velocity: f32,
}

fn setup_level(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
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