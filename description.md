project description :

rt
available
Repo to create for this project
https://learn.reboot01.com/git/dalhayki/rt
rust
672 kB
algo
55%
rust
45%
1
Mandatory
There are two ways to render a 3d scene into a 2d image: rasterization, which converts the shapes and geometric figures to pixels and applies calculations to obtain the color, the shadows, the refraction, etc... of those pixels. The other method is called ray tracing and consists in drawing each pixel with its color, shadows, refraction, reflection, etc.... already present from the start.

Imagine a camera pointing at a scene, and from that camera, a bunch of rays are coming, which bounce from object to object until they reach the light source (lamp, sun, etc...). This is basically how a ray tracer works.

In ray tracing each of these rays can be seen as a pixel in the image captured by the camera. Recursively the ray tracer will calculate where the light comes from in that pixel, allowing to give that pixel a color with some shadow aspect, some refraction aspect, and so on.

To understand better how ray tracing works, it is highly suggested that you search online this subject, as it can get quite complicated.

Below is an example of an image which your ray tracer should be able to produce:

image.png

The image generated includes reflection that is one of the required bonus features. More information below.

Objectives
In this project, you have to implement the ray tracer method in order to be able to render a computer generated image containing a few objects.

When building your ray tracer, you have to take some points into consideration:

You need to be able to create at least 4 simple objects: a sphere, a cube, a flat plane and a cylinder.

Your program must be able to change an object's location before creating the image. (Example: render a sphere with its center on the point (1,1,1)).

You have to be able to look at the same scene from different angles by moving the camera/point of view.

You also have to implement simple light management, which includes: different brightness and shadows.

As your ray tracer will probably be a bit slow to render high resolution scenes, you should make 4 .ppm images for the auditors to evaluate. The scenarios of these 4 images that you have to create consist of:

A scene with a sphere;

A scene with a flat plane and a cube with lower brightness than in the sphere image;

A scene with one of each of all the objects (one cube, one sphere, one cylinder and one flat plane);

A scene like the previous one, but with the camera in another position (thus generating the same image from a different perspective).

All the images should be in the format of 800x600. However, while testing, you should use smaller resolution images in order to reduce your rendering time (a 1200x1000 can take up to 40 mins to create). It would be best to consider the possibility of changing the output image's resolution easily.

Another aspect you should consider is that the auditor will have to use your ray tracer, so make it as usable and optimized as possible. You should provide the auditor clear documentation.

Documentation
By documentation, we mean the explanation of how the ray tracer works and how to work with it, for example: how to create an object, how to change brightness in a scene, etc... After reading the documentation, a new user of your ray tracer has to be able to use it without much guessing work.

You will have to create a markdown file, which will have to contain:

Explanation on the features of your ray tracer

Code examples and explanations on how to:

Create an instance of each object (a sphere, a cube, a flat plane and a cylinder)

Change the brightness

Change the camera position and angle

Instructions
In order to render images you will create a .ppm file. A .ppm file consists of an image header and an image body. Example:

P3              \
4 4              > Image Header
255             /
0 0 0           \
0 0 0            \
0 0 0            |
255 0 255        |
100 0 0          |
0 255 175        |
0 0 0            |
0 0 0             > Image Body
0 0 0            |
0 0 0            |
015 175          |
0 0 0            |
255 0 255        |
0 0 0            |
0 0 0            /
255 255 255     /
The image header consists of three lines:

The first one is the image format: what type of PPM (full color, ASCII encoding) image it is. P3 stands for the Portable PixMap type, so you will be using this one.

The following stands for how many columns and rows of pixels the image will contain.

The third line is the maximum color value, 255 is the most common value since the rgb color code is very well known.

All the other lines below are the rgb values for each pixel, for example the first line of the image body represents a black pixel (rgb(0,0,0) -> black). Each line represents one pixel, starting on the top left corner transitioning to the right and, in this case, the fifth line is the pixel in the first row on the second column.

So with this in mind, you will have to make an algorithm that fills a file by printing each line. You can use the cargo command this way: cargo run > output.ppm. This will print the standard output to the file output.ppm.

In order to create the previously mentioned objects, you will need to search online for documentation about the geometrics of each.

Bonus
As bonus for this project you can implement:

Textures to the surfaces of the objects

Reflection and refraction effects on the objects (make them shiny or reflective)

Add particles

Add fluids

Consider putting your bonuses behind command-line flags to achieve a reasonable performance standard defined above. For example, to render textures on your image, you can use a flag -t. Otherwise, textures will be ignored.

This project will help you learn about:

Ray Tracing

Computer generated imagery (CGI)

Algorithms

Geometry and maths

Something is wrong ?
Submit an issue
or even better
propose a change !


project audit question : 


Functional
Using the ray tracer construct any scene you want, including at least one of all objects. (this can take a while to render, so in the meantime you can skip the first two questions and answer the following ones)
Does the image correspond to the scene you created?
Is it possible for you to reduce the resolution of the output image?
Move the camera and render the same scene.
Does the image correspond to the same scene, but from a different perspective?
Did the student provide 4 .ppm pictures?
Does one of these images consist of a scene with a sphere?
Does one of these images consist of a scene with a flat plane and a cube with lower brightness than in the sphere image?
Does one of these images consist of a scene with one of each of all the objects (one cube, one sphere, one cylinder and one flat plane)?
Does one of these images consist of a scene like the previous one, but with the camera in another position (thus generating the same image from a different perspective)?
Considering all of the previous pictures, can you see shadows from the objects?
Did the student provide clear documentation for the ray tracer on how to use it (create elements, change brightness and move the camera)?
Bonus
+Is it possible to add textures to the surface of the objects?
+Is it possible to make reflective and/or refractive objects?
+Is it possible to add particles?
+Is it possible to add fluids?



focus on that and understand it very very very well : 
more explainable note  : 

1️⃣What is this project about (simple idea)

Your project is to build a basic 3D renderer using Ray Tracing in Rust.

Instead of drawing shapes directly on the screen, your program:

Pretends there is a camera

Shoots one ray per pixel

Each ray:

Starts from the camera

Goes into the scene

Hits objects (sphere, cube, plane, cylinder)

Calculates:

Color

Light

Shadow

(Bonus: reflection, refraction)

The final color is written into a .ppm image file

👉 Each pixel = one ray

2️⃣ Rasterization vs Ray Tracing (why ray tracing)
Rasterization (NOT what you do)

Used by games

Draws triangles → pixels

Faster, but less realistic

Ray Tracing (WHAT YOU DO)

Shoots rays from camera

More realistic lighting & shadows

Slower but better visuals

That’s why rendering 800x600 can already take time.

3️⃣ Output: what your program creates

Your program prints text, not images directly.

You run:

cargo run > image.ppm


This creates a PPM file.

4️⃣ What is a .ppm file (important for audit)

PPM is a very simple image format.

Header
P3
800 600
255


P3 → full color, ASCII

800 600 → width & height

255 → max color value

Body

Each line is:

R G B


Example:

255 0 0   → red
0 255 0   → green
0 0 0     → black


Your ray tracer’s main job:
👉 calculate R G B for every pixel.

5️⃣ Objects you MUST support (mandatory)

You must implement at least these 4 objects:

Object	Meaning
Sphere	Ball
Cube	Box
Plane	Flat surface (floor/wall)
Cylinder	Tube shape
Important

Each object must:

Have a position

Be movable (example: sphere at (1, 1, 1))

Be intersectable by a ray

So you must implement ray–object intersection math.

6️⃣ Camera (very important)

You must be able to:

Move the camera

Change where it looks from

Render the same scene from different angles

Example:

Camera at (0,0,-5)
Camera at (5,2,-5)


Auditors will check:

“Is this the same scene from a different perspective?”

7️⃣ Light & brightness (mandatory)

You need simple lighting, not advanced physics.

Must include:

Light source (lamp / sun)

Brightness control

Shadows

Shadows

If:

Ray hits object

Ray from hit point to light is blocked

👉 Pixel is darker (shadow)

Auditors WILL check shadows 👀

8️⃣ Resolution control (mandatory)

Your program must allow:

Easy change of resolution

Example: 200x150 for testing

Final images: 800x600

Auditors will ask:

“Can you reduce the resolution?”

9️⃣ The 4 REQUIRED images (VERY IMPORTANT)

You MUST submit 4 .ppm images:

1️⃣ Sphere scene

Only a sphere

Proper lighting

2️⃣ Plane + cube

Flat plane

Cube

Lower brightness than the sphere image

3️⃣ All objects

1 sphere

1 cube

1 plane

1 cylinder

4️⃣ Same as image 3, different camera

Same objects

Camera moved

Different perspective

❗ Missing ANY of these = fail

🔟 Documentation (mandatory)

You MUST write a Markdown file explaining:

Explain:

How your ray tracer works

How rays are cast

How objects are handled

Show code examples for:

Creating a sphere

Creating a cube

Creating a plane

Creating a cylinder

Changing brightness

Moving the camera

Auditors will read this and try to use your program.

1️⃣1️⃣ Bonus features (optional)

If you want extra points:

✅ Textures

Image or pattern on surfaces

✅ Reflection / Refraction

Mirror-like objects

Glass effects

✅ Particles

Smoke, sparks, etc.

✅ Fluids

Water simulation (very hard)

💡 Tip:
Put bonuses behind CLI flags, like:

cargo run -- -r   # reflections
cargo run -- -t   # textures

1️⃣2️⃣ What auditors will ask (translated simply)

They will check:

Can you render a scene with all objects?

Does the image match what you described?

Can you change resolution?

Can you move the camera?

Are there 4 images?

Are there shadows?

Is the documentation clear?

(Bonus) Do reflections/textures work?

1️⃣3️⃣ What you are REALLY being tested on

This project tests:

Geometry & math

Algorithms

Rust structure

Clean design

Understanding of ray tracing

Ability to explain your code

1️⃣4️⃣ Simple mental model (remember this)
For each pixel:
    create ray
    find nearest object hit
    compute lighting
    apply shadow
    return color


If you understand this loop → you understand the project