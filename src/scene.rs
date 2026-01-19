use crate::math::{Color, Point3, Ray, Vec3};
use crate::objects::{Cube, Cylinder, Plane, Sphere};
use crate::ray::{HitRecord, Hittable, Material};

pub struct Light {
    pub position: Point3,
    pub intensity: f64,
    pub color: Color,
}

impl Light {
    pub fn new(position: Point3, intensity: f64, color: Color) -> Self {
        Self {
            position,
            intensity,
            color,
        }
    }

    pub fn white(position: Point3, intensity: f64) -> Self {
        Self::new(position, intensity, Color::rgb(255.0, 255.0, 255.0))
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
        let shadow_ray = Ray::new(point + direction.normalize() * 0.001, direction.normalize());

        if let Some(hit) = self.hit(&shadow_ray, 0.001, distance - 0.001) {
            hit.t < distance
        } else {
            false
        }
    }
}


