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
    
    // Enhanced sphere with vibrant red color
    scene.add_sphere(
        Point3::new(0.0, 0.0, 0.0),
        1.0,
        Color::rgb(255.0, 80.0, 80.0),
        Material::diffuse(Color::rgb(255.0, 80.0, 80.0)),
    );

    // Multiple lights for better illumination
    scene.add_light(Light::white(Point3::new(4.0, 4.0, -4.0), 3.0));
    scene.add_light(Light::white(Point3::new(-2.0, 3.0, -3.0), 1.5));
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
    
    // Enhanced floor with better color
    scene.add_plane(
        Point3::new(0.0, -2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Color::rgb(200.0, 200.0, 210.0),
        Material::diffuse(Color::rgb(200.0, 200.0, 210.0)),
    );

    // Enhanced cube with vibrant blue color
    scene.add_cube(
        Point3::new(0.0, 0.0, 0.0),
        1.5,
        Color::rgb(70.0, 130.0, 255.0),
        Material::diffuse(Color::rgb(70.0, 130.0, 255.0)),
    );

    // Lower brightness but clearer with better positioned light
    scene.add_light(Light::white(Point3::new(3.5, 3.5, -3.5), 1.2));
    scene.add_light(Light::white(Point3::new(-2.0, 2.5, -2.5), 0.6));
    scene.set_ambient_light(0.18);

    let camera = Camera::new(
        Point3::new(0.0, 0.0, -5.0),
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        90.0,
        4.0 / 3.0,
    );

    (scene, camera)
}

fn create_scene_3() -> (Scene, Camera) {
    let mut scene = Scene::new();
    
    // Enhanced floor with lighter, clearer color
    scene.add_plane(
        Point3::new(0.0, -2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Color::rgb(220.0, 220.0, 225.0),
        Material::diffuse(Color::rgb(220.0, 220.0, 225.0)),
    );

    // Enhanced sphere - vibrant coral red
    scene.add_sphere(
        Point3::new(-2.0, 0.0, 0.0),
        1.0,
        Color::rgb(255.0, 90.0, 90.0),
        Material::diffuse(Color::rgb(255.0, 90.0, 90.0)),
    );

    // Enhanced cube - bright blue
    scene.add_cube(
        Point3::new(2.0, 0.0, 0.0),
        1.5,
        Color::rgb(80.0, 140.0, 255.0),
        Material::diffuse(Color::rgb(80.0, 140.0, 255.0)),
    );

    // Enhanced cylinder - vibrant green
    scene.add_cylinder(
        Point3::new(0.0, 0.0, 2.0),
        Vec3::new(0.0, 1.0, 0.0),
        0.8,
        2.0,
        Color::rgb(100.0, 220.0, 120.0),
        Material::diffuse(Color::rgb(100.0, 220.0, 120.0)),
    );

    // Multiple lights for better clarity and shadows
    scene.add_light(Light::white(Point3::new(4.0, 4.0, -4.0), 3.0));
    scene.add_light(Light::white(Point3::new(-3.0, 3.0, -3.0), 1.8));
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
    
    // Enhanced floor with lighter, clearer color
    scene.add_plane(
        Point3::new(0.0, -2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Color::rgb(220.0, 220.0, 225.0),
        Material::diffuse(Color::rgb(220.0, 220.0, 225.0)),
    );

    // Enhanced sphere - vibrant coral red
    scene.add_sphere(
        Point3::new(-2.0, 0.0, 0.0),
        1.0,
        Color::rgb(255.0, 90.0, 90.0),
        Material::diffuse(Color::rgb(255.0, 90.0, 90.0)),
    );

    // Enhanced cube - bright blue
    scene.add_cube(
        Point3::new(2.0, 0.0, 0.0),
        1.5,
        Color::rgb(80.0, 140.0, 255.0),
        Material::diffuse(Color::rgb(80.0, 140.0, 255.0)),
    );

    // Enhanced cylinder - vibrant green
    scene.add_cylinder(
        Point3::new(0.0, 0.0, 2.0),
        Vec3::new(0.0, 1.0, 0.0),
        0.8,
        2.0,
        Color::rgb(100.0, 220.0, 120.0),
        Material::diffuse(Color::rgb(100.0, 220.0, 120.0)),
    );

    // Multiple lights for better clarity and shadows
    scene.add_light(Light::white(Point3::new(4.0, 4.0, -4.0), 3.0));
    scene.add_light(Light::white(Point3::new(-3.0, 3.0, -3.0), 1.8));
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

fn create_scene_with_bonus() -> (Scene, Camera) {
    let mut scene = Scene::new();
    
    // Enhanced floor
    scene.add_plane(
        Point3::new(0.0, -2.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Color::rgb(220.0, 220.0, 225.0),
        Material::diffuse(Color::rgb(220.0, 220.0, 225.0)),
    );

    // Enhanced reflective sphere - brighter mirror
    scene.add_sphere(
        Point3::new(-2.0, 0.0, 0.0),
        1.0,
        Color::rgb(240.0, 240.0, 250.0),
        Material::reflective(Color::rgb(240.0, 240.0, 250.0), 0.85),
    );

    // Enhanced refractive sphere - clearer glass with better color
    scene.add_sphere(
        Point3::new(2.0, 0.0, 0.0),
        1.0,
        Color::rgb(180.0, 220.0, 255.0),
        Material::refractive(Color::rgb(180.0, 220.0, 255.0), 1.5),
    );

    // Enhanced cube - vibrant purple
    scene.add_cube(
        Point3::new(0.0, 0.0, 2.0),
        1.5,
        Color::rgb(180.0, 120.0, 255.0),
        Material::diffuse(Color::rgb(180.0, 120.0, 255.0)),
    );

    // Additional colored sphere for reflections/refractions to show
    scene.add_sphere(
        Point3::new(0.0, 2.5, 1.0),
        0.6,
        Color::rgb(255.0, 150.0, 100.0),
        Material::diffuse(Color::rgb(255.0, 150.0, 100.0)),
    );

    // Multiple lights for better clarity
    scene.add_light(Light::white(Point3::new(4.0, 4.0, -4.0), 3.0));
    scene.add_light(Light::white(Point3::new(-3.0, 3.0, -3.0), 2.0));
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
        5 => create_scene_with_bonus(),
        _ => {
            eprintln!("Invalid scene number. Use 1-5.");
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

