use crate::math::{Color, Ray};
use crate::ray::{HitRecord, Material};
use crate::scene::Scene;

pub struct RayTracer {
    pub max_depth: usize,
    pub enable_reflection: bool,
    pub enable_refraction: bool,
}

impl RayTracer {
    pub fn new() -> Self {
        Self {
            max_depth: 5,
            enable_reflection: false,
            enable_refraction: false,
        }
    }

    pub fn with_reflection(mut self, enable: bool) -> Self {
        self.enable_reflection = enable;
        self
    }

    pub fn with_refraction(mut self, enable: bool) -> Self {
        self.enable_refraction = enable;
        self
    }

    pub fn trace(&self, ray: &Ray, scene: &Scene, depth: usize) -> Color {
        if depth >= self.max_depth {
            return Color::rgb(0.0, 0.0, 0.0);
        }

        if let Some(hit) = scene.hit(ray, 0.001, f64::INFINITY) {
            let mut color = self.compute_lighting(&hit, scene, ray);

            // Handle reflection
            if self.enable_reflection {
                if let Material::Reflective { reflectivity, .. } = hit.material {
                    if reflectivity > 0.0 {
                        let reflected = ray.direction.reflect(hit.normal);
                        let reflected_ray = Ray::new(hit.point + hit.normal * 0.001, reflected);
                        let reflected_color = self.trace(&reflected_ray, scene, depth + 1);
                        color = color * (1.0 - reflectivity) + reflected_color * reflectivity;
                    }
                }
            }

            // Handle refraction
            if self.enable_refraction {
                if let Material::Refractive { ior, .. } = hit.material {
                    let refraction_color = self.compute_refraction(ray, &hit, scene, ior, depth);
                    color = color * 0.7 + refraction_color * 0.3;
                }
            }

            // Clamp final color
            Color::new(
                color.x.min(255.0).max(0.0),
                color.y.min(255.0).max(0.0),
                color.z.min(255.0).max(0.0),
            )
        } else {
            // Consistent attractive background color (soft sky blue)
            Color::rgb(210.0, 235.0, 255.0) * 0.45
        }
    }

    fn compute_lighting(&self, hit: &HitRecord, scene: &Scene, ray: &Ray) -> Color {
        let mut color = hit.color * scene.ambient_light;

        for light in &scene.lights {
            let light_dir = light.position - hit.point;
            let distance = light_dir.length();
            let light_dir_norm = light_dir / distance;

            // Soft shadow calculation (area lights)
            let shadow_factor = if light.radius > 0.0 {
                scene.get_shadow_factor(hit.point, light, 16) // 16 samples for soft shadows
            } else {
                // Hard shadow for point lights
                if scene.is_in_shadow(hit.point, light.position) {
                    0.0
                } else {
                    1.0
                }
            };

            if shadow_factor <= 0.0 {
                continue;
            }

            // Diffuse lighting (Lambertian)
            let diffuse = hit.normal.dot(light_dir_norm).max(0.0);
            
            // Specular highlights (Phong model)
            let view_dir = -ray.direction.normalize();
            let reflect_dir = light_dir_norm.reflect(hit.normal);
            let specular = view_dir.dot(reflect_dir).max(0.0);
            let shininess = 32.0; // Material shininess
            let specular_intensity = specular.powf(shininess) * 0.5; // 50% specular contribution
            
            // Better distance attenuation (realistic falloff)
            let attenuation = 1.0 / (1.0 + 0.09 * distance + 0.032 * distance * distance);
            let light_intensity = light.intensity * attenuation;
            
            // Combine diffuse and specular
            let total_light = (diffuse + specular_intensity) * light_intensity * shadow_factor;
            
            // Normalize light color contribution (0-1 range)
            let light_factor = total_light / 255.0;
            let light_contribution = light.color * light_factor;

            // Add light contribution to color (component-wise)
            color = color + hit.color.hadamard(light_contribution);
        }

        // Clamp color values to valid range
        Color::new(
            color.x.min(255.0).max(0.0),
            color.y.min(255.0).max(0.0),
            color.z.min(255.0).max(0.0),
        )
    }

    fn compute_refraction(
        &self,
        ray: &Ray,
        hit: &HitRecord,
        scene: &Scene,
        ior: f64,
        depth: usize,
    ) -> Color {
        let cos_theta = (-ray.direction).dot(hit.normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

        let cannot_refract = ior * sin_theta > 1.0;
        let direction = if cannot_refract {
            ray.direction.reflect(hit.normal)
        } else {
            let r_out_perp = (ray.direction + hit.normal * cos_theta) * ior;
            let r_out_parallel = hit.normal * -(1.0 - r_out_perp.length_squared()).abs().sqrt();
            r_out_perp + r_out_parallel
        };

        let refracted_ray = Ray::new(hit.point - hit.normal * 0.001, direction);
        self.trace(&refracted_ray, scene, depth + 1)
    }
}

