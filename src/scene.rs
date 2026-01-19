use crate::math::{Color, Point3, Ray, Vec3};
use crate::objects::{Cube, Cylinder, Plane, Sphere};
use crate::ray::{HitRecord, Hittable, Material};

pub struct Light {
    pub position: Point3,
    pub intensity: f64,
    pub color: Color,
    pub radius: f64, // For soft shadows (area light)
}

impl Light {
    pub fn new(position: Point3, intensity: f64, color: Color) -> Self {
        Self {
            position,
            intensity,
            color,
            radius: 0.0, // Point light by default
        }
    }

    pub fn white(position: Point3, intensity: f64) -> Self {
        Self::new(position, intensity, Color::rgb(255.0, 255.0, 255.0))
    }

    pub fn area_light(position: Point3, intensity: f64, color: Color, radius: f64) -> Self {
        Self {
            position,
            intensity,
            color,
            radius,
        }
    }

    pub fn white_area(position: Point3, intensity: f64, radius: f64) -> Self {
        Self::area_light(position, intensity, Color::rgb(255.0, 255.0, 255.0), radius)
    }
}

pub struct Scene {
    pub objects: Vec<Box<dyn Hittable>>,
    pub lights: Vec<Light>,
    pub ambient_light: f64,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
            lights: Vec::new(),
            ambient_light: 0.1,
        }
    }

    pub fn add_sphere(&mut self, center: Point3, radius: f64, color: Color, material: Material) {
        self.objects.push(Box::new(Sphere::new(center, radius, color, material)));
    }

    pub fn add_cube(&mut self, center: Point3, size: f64, color: Color, material: Material) {
        self.objects.push(Box::new(Cube::new(center, size, color, material)));
    }

    pub fn add_plane(&mut self, point: Point3, normal: Vec3, color: Color, material: Material) {
        self.objects.push(Box::new(Plane::new(point, normal, color, material)));
    }

    pub fn add_cylinder(
        &mut self,
        center: Point3,
        axis: Vec3,
        radius: f64,
        height: f64,
        color: Color,
        material: Material,
    ) {
        self.objects.push(Box::new(Cylinder::new(
            center, axis, radius, height, color, material,
        )));
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn set_ambient_light(&mut self, ambient: f64) {
        self.ambient_light = ambient;
    }

    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut closest_hit: Option<HitRecord> = None;
        let mut closest_t = t_max;

        for object in &self.objects {
            if let Some(hit) = object.hit(ray, t_min, closest_t) {
                if hit.t < closest_t {
                    closest_t = hit.t;
                    closest_hit = Some(hit);
                }
            }
        }

        closest_hit
    }

    pub fn is_in_shadow(&self, point: Point3, light_pos: Point3) -> bool {
        let direction = light_pos - point;
        let distance = direction.length();
        // Better shadow bias to prevent shadow acne
        let bias = 0.0001;
        let shadow_ray = Ray::new(point + direction.normalize() * bias, direction.normalize());

        if let Some(hit) = self.hit(&shadow_ray, bias, distance - bias) {
            hit.t < distance
        } else {
            false
        }
    }

    // Soft shadow calculation for area lights
    pub fn get_shadow_factor(&self, point: Point3, light: &Light, samples: usize) -> f64 {
        if light.radius <= 0.0 {
            // Point light - hard shadow
            return if self.is_in_shadow(point, light.position) { 0.0 } else { 1.0 };
        }

        // Area light - soft shadow with better sampling
        let mut unblocked = 0.0;
        
        // Use point position as seed for consistent sampling
        let seed = ((point.x * 73856093.0) as u64) ^ 
                   ((point.y * 19349663.0) as u64) ^ 
                   ((point.z * 83492791.0) as u64);
        
        // Simple hash function for pseudo-random
        let hash = |n: u64| -> u64 {
            let mut x = n;
            x ^= x >> 33;
            x = x.wrapping_mul(0xff51afd7ed558ccd);
            x ^= x >> 33;
            x = x.wrapping_mul(0xc4ceb9fe1a85ec53);
            x ^= x >> 33;
            x
        };

        // Build coordinate system for light disk
        let to_light = (light.position - point).normalize();
        let up = if to_light.y.abs() < 0.9 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let right = to_light.cross(up).normalize();
        let up_rot = right.cross(to_light).normalize();

        for i in 0..samples {
            let rng = hash(seed.wrapping_add(i as u64));
            
            // Generate random point on light disk (uniform distribution)
            let angle = (rng as f64 / u64::MAX as f64) * 2.0 * std::f64::consts::PI;
            let rng2 = hash(rng.wrapping_add(1));
            let radius_factor = ((rng2 as f64 / u64::MAX as f64)).sqrt(); // sqrt for uniform disk
            
            let offset = right * (angle.cos() * light.radius * radius_factor) +
                        up_rot * (angle.sin() * light.radius * radius_factor);
            
            let light_sample = light.position + offset;
            
            if !self.is_in_shadow(point, light_sample) {
                unblocked += 1.0;
            }
        }
        
        unblocked / samples as f64
    }
}


