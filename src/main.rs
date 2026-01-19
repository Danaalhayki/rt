mod camera;
mod math;
mod objects;
mod ppm;
mod ray;
mod scene;
mod tracer;

use clap::Parser;
use math::{Color, Point3, Vec3};
use ray::Material;
use scene::{Light, Scene};
use tracer::RayTracer;
use camera::Camera;
use ppm::PPMWriter;
use std::io::{self, Write};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Image width
    #[arg(short, long, default_value_t = 800)]
    width: usize,

    /// Image height
    #[arg(short, long, default_value_t = 600)]
    height: usize,

    /// Scene number (1-4 for required scenes, 5 for custom)
    #[arg(short, long, default_value_t = 1)]
    scene: u8,

    /// Enable reflections
    #[arg(short = 'r', long)]
    reflection: bool,

    /// Enable refractions
    #[arg(short = 'f', long)]
    refraction: bool,

    /// Enable textures (bonus)
    #[arg(short = 't', long)]
    textures: bool,
}

fn create_scene_1() -> (Scene, Camera) {
    let mut scene = Scene::new();
    
    // Floor plane for the sphere to cast shadow on
    scene.add_plane(
        Point3::new(0.0, -2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Color::rgb(230.0, 230.0, 235.0),
        Material::diffuse(Color::rgb(230.0, 230.0, 235.0)),
    );
    
    // Attractive coral rose sphere - warm and vibrant (sitting on floor)
    // Floor is at y = -2.0, sphere radius = 1.0, so center at y = -2.0 + 1.0 = -1.0
    scene.add_sphere(
        Point3::new(0.0, -1.0, 0.0),
        1.0,
        Color::rgb(255.0, 110.0, 125.0),
        Material::diffuse(Color::rgb(255.0, 110.0, 125.0)),
    );

    // Area lights positioned to create visible shadow on the floor
    scene.add_light(Light::white_area(Point3::new(4.0, 4.0, -4.0), 3.0, 0.5));
    scene.add_light(Light::white_area(Point3::new(-2.0, 3.0, -3.0), 1.5, 0.3));
    scene.set_ambient_light(0.25);

    let camera = Camera::new(
        Point3::new(0.0, 0.0, -5.0),
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        90.0,
        4.0 / 3.0,
    );

    (scene, camera)
}

fn create_scene_2() -> (Scene, Camera) {
    let mut scene = Scene::new();
    
    // Consistent attractive floor - light neutral grey
    scene.add_plane(
        Point3::new(0.0, -2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Color::rgb(230.0, 230.0, 235.0),
        Material::diffuse(Color::rgb(230.0, 230.0, 235.0)),
    );

    // Rich vibrant blue cube - cool and attractive
    scene.add_cube(
        Point3::new(0.0, 0.0, 0.0),
        1.5,
        Color::rgb(60.0, 150.0, 255.0),
        Material::diffuse(Color::rgb(60.0, 150.0, 255.0)),
    );

    // Enhanced lighting to make cube edges more visible
    // Multiple lights at different angles create contrast between faces
    scene.add_light(Light::white_area(Point3::new(5.0, 5.0, -4.0), 1.5, 0.3));  // Main light from front-right-top
    scene.add_light(Light::white_area(Point3::new(-4.0, 4.0, 3.0), 0.8, 0.3)); // Fill light from back-left
    scene.add_light(Light::white_area(Point3::new(0.0, 5.0, 0.0), 0.5, 0.2));   // Top light for edge definition
    scene.set_ambient_light(0.15);  // Slightly lower ambient for better contrast

    // Camera positioned at optimal angle to show cube edges clearly
    // View from side and above to reveal multiple faces and their edges
    let camera = Camera::new(
        Point3::new(4.0, 2.0, -4.5),  // Camera further right and higher for better edge visibility
        Point3::new(0.0, 0.0, 0.0),   // Looking at cube center
        Vec3::new(0.0, 1.0, 0.0),     // Up vector
        70.0,                          // Narrower FOV to focus on cube and show edges better
        4.0 / 3.0,
    );

    (scene, camera)
}

fn create_scene_3() -> (Scene, Camera) {
    let mut scene = Scene::new();
    
    // Consistent attractive floor - light neutral grey
    scene.add_plane(
        Point3::new(0.0, -2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Color::rgb(230.0, 230.0, 235.0),
        Material::diffuse(Color::rgb(230.0, 230.0, 235.0)),
    );

    // Attractive coral rose sphere (sitting on floor) - consistent with scene 1
    // Floor is at y = -2.0, sphere radius = 1.0, so center at y = -2.0 + 1.0 = -1.0
    scene.add_sphere(
        Point3::new(-2.0, -1.0, 0.0),
        1.0,
        Color::rgb(255.0, 110.0, 125.0),
        Material::diffuse(Color::rgb(255.0, 110.0, 125.0)),
    );

    // Rich vibrant blue cube (sitting on floor) - consistent with scene 2
    // Floor is at y = -2.0, cube size = 1.5, so center at y = -2.0 + 0.75 = -1.25
    scene.add_cube(
        Point3::new(2.0, -1.25, 0.0),
        1.5,
        Color::rgb(60.0, 150.0, 255.0),
        Material::diffuse(Color::rgb(60.0, 150.0, 255.0)),
    );

    // Attractive amber gold cylinder (sitting on floor) - warm complementary color
    // Floor is at y = -2.0, cylinder height = 2.0, so center at y = -2.0 + 1.0 = -1.0
    scene.add_cylinder(
        Point3::new(0.0, -1.0, 2.0),
        Vec3::new(0.0, 1.0, 0.0),
        0.8,
        2.0,
        Color::rgb(255.0, 180.0, 80.0),
        Material::diffuse(Color::rgb(255.0, 180.0, 80.0)),
    );

    // Area lights for soft shadows and better clarity
    scene.add_light(Light::white_area(Point3::new(4.0, 4.0, -4.0), 3.0, 0.6));
    scene.add_light(Light::white_area(Point3::new(-3.0, 3.0, -3.0), 1.8, 0.4));
    scene.set_ambient_light(0.25);

    let camera = Camera::new(
        Point3::new(0.0, 0.0, -5.0),
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        90.0,
        4.0 / 3.0,
    );

    (scene, camera)
}

fn create_scene_4() -> (Scene, Camera) {
    let mut scene = Scene::new();
    
    // Consistent attractive floor - light neutral grey
    scene.add_plane(
        Point3::new(0.0, -2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Color::rgb(230.0, 230.0, 235.0),
        Material::diffuse(Color::rgb(230.0, 230.0, 235.0)),
    );

    // Attractive coral rose sphere (sitting on floor) - consistent with scene 1
    // Floor is at y = -2.0, sphere radius = 1.0, so center at y = -2.0 + 1.0 = -1.0
    scene.add_sphere(
        Point3::new(-2.0, -1.0, 0.0),
        1.0,
        Color::rgb(255.0, 110.0, 125.0),
        Material::diffuse(Color::rgb(255.0, 110.0, 125.0)),
    );

    // Rich vibrant blue cube (sitting on floor) - consistent with scene 2
    // Floor is at y = -2.0, cube size = 1.5, so center at y = -2.0 + 0.75 = -1.25
    scene.add_cube(
        Point3::new(2.0, -1.25, 0.0),
        1.5,
        Color::rgb(60.0, 150.0, 255.0),
        Material::diffuse(Color::rgb(60.0, 150.0, 255.0)),
    );

    // Attractive amber gold cylinder (sitting on floor) - warm complementary color
    // Floor is at y = -2.0, cylinder height = 2.0, so center at y = -2.0 + 1.0 = -1.0
    scene.add_cylinder(
        Point3::new(0.0, -1.0, 2.0),
        Vec3::new(0.0, 1.0, 0.0),
        0.8,
        2.0,
        Color::rgb(255.0, 180.0, 80.0),
        Material::diffuse(Color::rgb(255.0, 180.0, 80.0)),
    );

    // Area lights for soft shadows and better clarity
    scene.add_light(Light::white_area(Point3::new(4.0, 4.0, -4.0), 3.0, 0.6));
    scene.add_light(Light::white_area(Point3::new(-3.0, 3.0, -3.0), 1.8, 0.4));
    scene.set_ambient_light(0.25);

    // Different camera position - better angle
    let camera = Camera::new(
        Point3::new(5.0, 2.0, -5.0),
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        90.0,
        4.0 / 3.0,
    );

    (scene, camera)
}

// Helper function to create the base scene with all objects (same as scene 3/4)
fn create_base_scene() -> Scene {
    let mut scene = Scene::new();
    
    // Consistent attractive floor - light neutral grey
    scene.add_plane(
        Point3::new(0.0, -2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Color::rgb(230.0, 230.0, 235.0),
        Material::diffuse(Color::rgb(230.0, 230.0, 235.0)),
    );

    // Attractive coral rose sphere (sitting on floor)
    scene.add_sphere(
        Point3::new(-2.0, -1.0, 0.0),
        1.0,
        Color::rgb(255.0, 110.0, 125.0),
        Material::diffuse(Color::rgb(255.0, 110.0, 125.0)),
    );

    // Rich vibrant blue cube (sitting on floor)
    scene.add_cube(
        Point3::new(2.0, -1.25, 0.0),
        1.5,
        Color::rgb(60.0, 150.0, 255.0),
        Material::diffuse(Color::rgb(60.0, 150.0, 255.0)),
    );

    // Attractive amber gold cylinder (sitting on floor)
    scene.add_cylinder(
        Point3::new(0.0, -1.0, 2.0),
        Vec3::new(0.0, 1.0, 0.0),
        0.8,
        2.0,
        Color::rgb(255.0, 180.0, 80.0),
        Material::diffuse(Color::rgb(255.0, 180.0, 80.0)),
    );

    // Area lights for soft shadows and better clarity
    scene.add_light(Light::white_area(Point3::new(4.0, 4.0, -4.0), 3.0, 0.6));
    scene.add_light(Light::white_area(Point3::new(-3.0, 3.0, -3.0), 1.8, 0.4));
    scene.set_ambient_light(0.25);
    
    scene
}

fn create_scene_5() -> (Scene, Camera) {
    // Same scene as scene 4, but camera from top
    let scene = create_base_scene();
    
    // Camera from top looking down
    let camera = Camera::new(
        Point3::new(0.0, 6.0, 0.0),  // High above, looking down
        Point3::new(0.0, 0.0, 0.0),  // Looking at scene center
        Vec3::new(0.0, 0.0, -1.0),   // Up vector pointing in -Z direction for top view
        90.0,
        4.0 / 3.0,
    );

    (scene, camera)
}

fn create_scene_6() -> (Scene, Camera) {
    // Same scene as scene 4, but camera from right
    let scene = create_base_scene();
    
    // Camera from right side
    let camera = Camera::new(
        Point3::new(6.0, 1.0, 0.0),  // To the right, eye level
        Point3::new(0.0, 0.0, 0.0),   // Looking at scene center
        Vec3::new(0.0, 1.0, 0.0),     // Up vector
        90.0,
        4.0 / 3.0,
    );

    (scene, camera)
}

fn create_scene_7() -> (Scene, Camera) {
    // Same scene as scene 4, but camera from left
    let scene = create_base_scene();
    
    // Camera from left side
    let camera = Camera::new(
        Point3::new(-6.0, 1.0, 0.0),  // To the left, eye level
        Point3::new(0.0, 0.0, 0.0),   // Looking at scene center
        Vec3::new(0.0, 1.0, 0.0),     // Up vector
        90.0,
        4.0 / 3.0,
    );

    (scene, camera)
}

fn create_scene_with_bonus() -> (Scene, Camera) {
    let mut scene = Scene::new();
    
    // Consistent attractive floor - light neutral grey
    scene.add_plane(
        Point3::new(0.0, -2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Color::rgb(230.0, 230.0, 235.0),
        Material::diffuse(Color::rgb(230.0, 230.0, 235.0)),
    );

    // Attractive reflective sphere - bright mirror with slight warm tint
    scene.add_sphere(
        Point3::new(-2.0, 0.0, 0.0),
        1.0,
        Color::rgb(245.0, 245.0, 250.0),
        Material::reflective(Color::rgb(245.0, 245.0, 250.0), 0.85),
    );

    // Attractive refractive sphere - clear glass with cool blue tint
    scene.add_sphere(
        Point3::new(2.0, 0.0, 0.0),
        1.0,
        Color::rgb(200.0, 230.0, 255.0),
        Material::refractive(Color::rgb(200.0, 230.0, 255.0), 1.5),
    );

    // Attractive amber gold cube - warm complementary color
    scene.add_cube(
        Point3::new(0.0, 0.0, 2.0),
        1.5,
        Color::rgb(255.0, 180.0, 80.0),
        Material::diffuse(Color::rgb(255.0, 180.0, 80.0)),
    );

    // Additional coral rose sphere for reflections/refractions - consistent palette
    scene.add_sphere(
        Point3::new(0.0, 2.5, 1.0),
        0.6,
        Color::rgb(255.0, 110.0, 125.0),
        Material::diffuse(Color::rgb(255.0, 110.0, 125.0)),
    );

    // Area lights for soft shadows and better clarity
    scene.add_light(Light::white_area(Point3::new(4.0, 4.0, -4.0), 3.0, 0.6));
    scene.add_light(Light::white_area(Point3::new(-3.0, 3.0, -3.0), 2.0, 0.4));
    scene.set_ambient_light(0.25);

    let camera = Camera::new(
        Point3::new(0.0, 0.0, -5.0),
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        90.0,
        4.0 / 3.0,
    );

    (scene, camera)
}

fn main() {
    let args = Args::parse();

    let (scene, camera) = match args.scene {
        1 => create_scene_1(),
        2 => create_scene_2(),
        3 => create_scene_3(),
        4 => create_scene_4(),
        5 => create_scene_5(),
        6 => create_scene_6(),
        7 => create_scene_7(),
        8 => create_scene_with_bonus(),
        _ => {
            eprintln!("Invalid scene number. Use 1-8.");
            eprintln!("  Scenes 1-4: Required scenes");
            eprintln!("  Scene 5: Top view");
            eprintln!("  Scene 6: Right view");
            eprintln!("  Scene 7: Left view");
            eprintln!("  Scene 8: Bonus scene (reflection/refraction)");
            std::process::exit(1);
        }
    };

    let tracer = RayTracer::new()
        .with_reflection(args.reflection)
        .with_refraction(args.refraction);

    let writer = PPMWriter::new(args.width, args.height);
    writer.write_header();

    let _aspect_ratio = args.width as f64 / args.height as f64;

    for j in (0..args.height).rev() {
        eprint!("\rScanlines remaining: {} ", j);
        io::stderr().flush().unwrap();

        for i in 0..args.width {
            let u = i as f64 / (args.width - 1) as f64;
            let v = j as f64 / (args.height - 1) as f64;

            let ray = camera.get_ray(u, v);
            let color = tracer.trace(&ray, &scene, 0);
            writer.write_pixel(color);
        }
    }

    eprintln!("\rDone!                            ");
}

