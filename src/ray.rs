use crate::math::{Color, Point3, Ray, Vec3};

pub struct HitRecord {
    pub point: Point3,
    pub normal: Vec3,
    pub t: f64,
    pub front_face: bool,
    pub color: Color,
    pub material: Material,
}

impl HitRecord {
    pub fn new(
        point: Point3,
        normal: Vec3,
        t: f64,
        ray: &Ray,
        color: Color,
        material: Material,
    ) -> Self {
        let front_face = ray.direction.dot(normal) < 0.0;
        let normal = if front_face { normal } else { -normal };
        Self {
            point,
            normal,
            t,
            front_face,
            color,
            material,
        }
    }
}

pub trait Hittable {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
}

#[derive(Debug, Clone, Copy)]
pub enum Material {
    Diffuse { albedo: Color },
    Reflective { albedo: Color, reflectivity: f64 },
    Refractive { albedo: Color, ior: f64 }, // Index of refraction
}

impl Material {
    pub fn diffuse(color: Color) -> Self {
        Self::Diffuse { albedo: color }
    }

    pub fn reflective(color: Color, reflectivity: f64) -> Self {
        Self::Reflective {
            albedo: color,
            reflectivity: reflectivity.clamp(0.0, 1.0),
        }
    }

    pub fn refractive(color: Color, ior: f64) -> Self {
        Self::Refractive { albedo: color, ior }
    }
}


