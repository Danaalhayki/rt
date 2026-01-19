use crate::math::{Point3, Ray, Vec3, Color};
use crate::ray::{HitRecord, Hittable, Material};

pub struct Sphere {
    pub center: Point3,
    pub radius: f64,
    pub color: Color,
    pub material: Material,
}

impl Sphere {
    pub fn new(center: Point3, radius: f64, color: Color, material: Material) -> Self {
        Self {
            center,
            radius,
            color,
            material,
        }
    }
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let oc = ray.origin - self.center;
        let a = ray.direction.length_squared();
        let half_b = oc.dot(ray.direction);
        let c = oc.length_squared() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;

        if discriminant < 0.0 {
            return None;
        }

        let sqrtd = discriminant.sqrt();
        let mut root = (-half_b - sqrtd) / a;
        
        if root < t_min || root > t_max {
            root = (-half_b + sqrtd) / a;
            if root < t_min || root > t_max {
                return None;
            }
        }

        let point = ray.at(root);
        let normal = (point - self.center) / self.radius;
        
        Some(HitRecord::new(
            point,
            normal,
            root,
            ray,
            self.color,
            self.material,
        ))
    }
}

pub struct Cube {
    pub center: Point3,
    pub size: f64,
    pub color: Color,
    pub material: Material,
}

impl Cube {
    pub fn new(center: Point3, size: f64, color: Color, material: Material) -> Self {
        Self {
            center,
            size,
            color,
            material,
        }
    }
}

impl Hittable for Cube {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let half_size = self.size / 2.0;
        let min = self.center - Vec3::new(half_size, half_size, half_size);
        let max = self.center + Vec3::new(half_size, half_size, half_size);

        let inv_dir = Vec3::new(
            1.0 / ray.direction.x,
            1.0 / ray.direction.y,
            1.0 / ray.direction.z,
        );

        let t1 = (min.x - ray.origin.x) * inv_dir.x;
        let t2 = (max.x - ray.origin.x) * inv_dir.x;
        let mut tmin = t1.min(t2);
        let mut tmax = t1.max(t2);

        let t1 = (min.y - ray.origin.y) * inv_dir.y;
        let t2 = (max.y - ray.origin.y) * inv_dir.y;
        tmin = tmin.max(t1.min(t2));
        tmax = tmax.min(t1.max(t2));

        let t1 = (min.z - ray.origin.z) * inv_dir.z;
        let t2 = (max.z - ray.origin.z) * inv_dir.z;
        tmin = tmin.max(t1.min(t2));
        tmax = tmax.min(t1.max(t2));

        if tmax < tmin || tmax < t_min || tmin > t_max {
            return None;
        }

        let t = if tmin > t_min { tmin } else { tmax };
        if t < t_min || t > t_max {
            return None;
        }

        let point = ray.at(t);
        let mut normal = Vec3::zero();
        let epsilon = 0.0001;

        if (point.x - min.x).abs() < epsilon {
            normal = Vec3::new(-1.0, 0.0, 0.0);
        } else if (point.x - max.x).abs() < epsilon {
            normal = Vec3::new(1.0, 0.0, 0.0);
        } else if (point.y - min.y).abs() < epsilon {
            normal = Vec3::new(0.0, -1.0, 0.0);
        } else if (point.y - max.y).abs() < epsilon {
            normal = Vec3::new(0.0, 1.0, 0.0);
        } else if (point.z - min.z).abs() < epsilon {
            normal = Vec3::new(0.0, 0.0, -1.0);
        } else if (point.z - max.z).abs() < epsilon {
            normal = Vec3::new(0.0, 0.0, 1.0);
        }

        Some(HitRecord::new(
            point,
            normal,
            t,
            ray,
            self.color,
            self.material,
        ))
    }
}

pub struct Plane {
    pub point: Point3,
    pub normal: Vec3,
    pub color: Color,
    pub material: Material,
}

impl Plane {
    pub fn new(point: Point3, normal: Vec3, color: Color, material: Material) -> Self {
        Self {
            point,
            normal: normal.normalize(),
            color,
            material,
        }
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denom = self.normal.dot(ray.direction);
        if denom.abs() < 1e-6 {
            return None;
        }

        let t = (self.point - ray.origin).dot(self.normal) / denom;
        if t < t_min || t > t_max {
            return None;
        }

        let point = ray.at(t);
        Some(HitRecord::new(
            point,
            self.normal,
            t,
            ray,
            self.color,
            self.material,
        ))
    }
}

pub struct Cylinder {
    pub center: Point3,
    pub axis: Vec3,
    pub radius: f64,
    pub height: f64,
    pub color: Color,
    pub material: Material,
}

impl Cylinder {
    pub fn new(
        center: Point3,
        axis: Vec3,
        radius: f64,
        height: f64,
        color: Color,
        material: Material,
    ) -> Self {
        Self {
            center,
            axis: axis.normalize(),
            radius,
            height,
            color,
            material,
        }
    }
}

impl Hittable for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut closest_hit: Option<HitRecord> = None;
        let mut closest_t = t_max;

        // Calculate cylinder bounds
        let half_height = self.height / 2.0;
        let bottom_center = self.center - self.axis * half_height;
        let top_center = self.center + self.axis * half_height;

        // Test curved side surface
        let oc = ray.origin - self.center;
        let a = ray.direction - self.axis * ray.direction.dot(self.axis);
        let b = oc - self.axis * oc.dot(self.axis);
        let c = b;

        let a_len_sq = a.length_squared();
        if a_len_sq > 1e-6 {
            let half_b = a.dot(c);
            let c_len_sq = c.length_squared();
            let discriminant = half_b * half_b - a_len_sq * (c_len_sq - self.radius * self.radius);

            if discriminant >= 0.0 {
                let sqrtd = discriminant.sqrt();
                let mut t = (-half_b - sqrtd) / a_len_sq;
                
                if t < t_min || t > closest_t {
                    t = (-half_b + sqrtd) / a_len_sq;
                }
                
                if t >= t_min && t <= closest_t {
                    let point = ray.at(t);
                    let dist_along_axis = (point - self.center).dot(self.axis);
                    
                    // Check if point is within height bounds
                    if dist_along_axis >= -half_height - 0.001 && dist_along_axis <= half_height + 0.001 {
                        let point_on_axis = self.center + self.axis * dist_along_axis;
                        let dist_from_center = (point - point_on_axis).length();
                        
                        if dist_from_center <= self.radius + 0.001 {
                            let normal = (point - point_on_axis).normalize();
                            let hit = HitRecord::new(
                                point,
                                normal,
                                t,
                                ray,
                                self.color,
                                self.material,
                            );
                            closest_t = t;
                            closest_hit = Some(hit);
                        }
                    }
                }
            }
        }

        // Test bottom cap (disk)
        let bottom_normal = -self.axis;
        let denom_bottom = bottom_normal.dot(ray.direction);
        if denom_bottom.abs() > 1e-6 {
            let t_bottom = (bottom_center - ray.origin).dot(bottom_normal) / denom_bottom;
            if t_bottom >= t_min && t_bottom < closest_t {
                let point = ray.at(t_bottom);
                let dist_from_bottom_center = (point - bottom_center).length();
                if dist_from_bottom_center <= self.radius + 0.001 {
                    let hit = HitRecord::new(
                        point,
                        bottom_normal,
                        t_bottom,
                        ray,
                        self.color,
                        self.material,
                    );
                    closest_t = t_bottom;
                    closest_hit = Some(hit);
                }
            }
        }

        // Test top cap (disk)
        let top_normal = self.axis;
        let denom_top = top_normal.dot(ray.direction);
        if denom_top.abs() > 1e-6 {
            let t_top = (top_center - ray.origin).dot(top_normal) / denom_top;
            if t_top >= t_min && t_top < closest_t {
                let point = ray.at(t_top);
                let dist_from_top_center = (point - top_center).length();
                if dist_from_top_center <= self.radius + 0.001 {
                    let hit = HitRecord::new(
                        point,
                        top_normal,
                        t_top,
                        ray,
                        self.color,
                        self.material,
                    );
                    closest_t = t_top;
                    closest_hit = Some(hit);
                }
            }
        }

        closest_hit
    }
}

