/** 🎨️ GLSL ES 3.00 sources of the WebGL2 backend: lit PBR-lite surfaces with vertex colours, unlit surfaces and lines, GPU skinning from a float palette texture (4 texels per joint matrix, one joint per row).
 * @see ../🟦️.ts */
import { SHADOW } from "../../🧬️contract/🟦️.ts";


/** 🔺️ Vertex stage: rigid (`uPaletteOffset < 0`, model matrix) or skinned (blend of up to four palette matrices). */
export const VERTEX_SOURCE = `#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;
layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec4 aColor;
layout(location = 3) in vec4 aJoints;
layout(location = 4) in vec4 aWeights;
uniform mat4 uViewProjection;
uniform mat4 uModel;
uniform sampler2D uPalette;
uniform int uPaletteOffset;
out vec3 vWorld;
out vec3 vNormal;
out vec4 vColor;
mat4 jointMatrix(float joint) {
  int row = uPaletteOffset + int(joint + 0.5);
  return mat4(texelFetch(uPalette, ivec2(0, row), 0), texelFetch(uPalette, ivec2(1, row), 0), texelFetch(uPalette, ivec2(2, row), 0), texelFetch(uPalette, ivec2(3, row), 0));
}
void main() {
  vec4 world;
  vec3 normal;
  if (uPaletteOffset >= 0) {
    mat4 skin = aWeights.x * jointMatrix(aJoints.x) + aWeights.y * jointMatrix(aJoints.y) + aWeights.z * jointMatrix(aJoints.z) + aWeights.w * jointMatrix(aJoints.w);
    world = skin * vec4(aPosition, 1.0);
    normal = mat3(skin) * aNormal;
  } else {
    world = uModel * vec4(aPosition, 1.0);
    normal = transpose(inverse(mat3(uModel))) * aNormal;
  }
  vWorld = world.xyz;
  vNormal = normal;
  vColor = aColor;
  gl_Position = uViewProjection * world;
}
`;

/** 🌒️ Depth-only stage of the shadow maps: the vertex stage with an empty fragment. */
export const DEPTH_SOURCE = `#version 300 es
precision highp float;
void main() {}
`;

/** 🖌️ Fragment stage: an unlit surface carries the contour of its round parts in the colour of the edges (`uContour`, one pixel wide where the interpolated normal turns away from the eye; a flat face has no turning normal and none), base colour x vertex colour, hemisphere ambient, one directional light, sun and sky shadows (see `SHADOW`), Blinn specular scaled by `(1 - roughness)^2`, emissive, double-sided normal flip, linear to sRGB (gamma 2.2), premultiplied output. */
export const FRAGMENT_SOURCE = `#version 300 es
precision highp float;
precision highp sampler2DShadow;
in vec3 vWorld;
in vec3 vNormal;
in vec4 vColor;
uniform vec4 uBase;
uniform vec4 uEmissiveUnlit;
uniform vec4 uSurface;
uniform vec4 uContour;
uniform vec3 uEye;
uniform vec3 uLightDirection;
uniform vec3 uLightColor;
uniform vec3 uSky;
uniform vec3 uGround;
uniform bool uShadows;
uniform mat4 uSun;
uniform mat4 uOverhead;
uniform sampler2DShadow uSunMap;
uniform sampler2DShadow uSkyMap;
out vec4 outColor;
float lightAt(sampler2DShadow map, vec3 at, vec2 offset) {
  return texture(map, vec3(at.xy + offset, min(at.z, 1.0) - ${SHADOW.bias}));
}
vec3 inMap(mat4 matrix, vec3 world) {
  return (matrix * vec4(world, 1.0)).xyz * 0.5 + 0.5;
}
float sunShadow(vec3 n) {
  vec2 texel = 1.0 / vec2(textureSize(uSunMap, 0));
  float width = 2.0 / length(vec3(uSun[0][0], uSun[1][0], uSun[2][0]));
  vec3 at = inMap(uSun, vWorld + n * width * texel.x * ${SHADOW.sunOffsetTexels});
  float sum = 0.0;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) sum += lightAt(uSunMap, at, vec2(x, y) * texel);
  return sum / 9.0;
}
float skyShadow(vec3 n) {
  vec2 width = 2.0 / vec2(length(vec3(uOverhead[0][0], uOverhead[1][0], uOverhead[2][0])), length(vec3(uOverhead[0][1], uOverhead[1][1], uOverhead[2][1])));
  vec2 radius = vec2(${SHADOW.skyRadiusM}) / width;
  vec3 at = inMap(uOverhead, vWorld + n * ${SHADOW.skyOffsetM});
  float sum = 0.0;
${SHADOW.skyTaps.map(([x, y]) => `  sum += lightAt(uSkyMap, at, vec2(${x.toFixed(2)}, ${y.toFixed(2)}) * radius);`).join("\n")}
  return mix(${SHADOW.skyFloor.toFixed(2)}, 1.0, sum / ${SHADOW.skyTaps.length.toFixed(1)});
}
void main() {
  vec4 albedo = uBase * vColor;
  float alpha = uSurface.w > 0.5 ? albedo.a : 1.0;
  vec3 color;
  if (uEmissiveUnlit.w > 0.5) {
    color = albedo.rgb + uEmissiveUnlit.rgb;
    vec3 round = normalize(vNormal);
    float bend = length(vec2(length(dFdx(round)), length(dFdy(round))));
    float facing = abs(dot(round, normalize(uEye - vWorld)));
    if (uContour.w > 0.5 && bend > 5e-3 && facing < sqrt(min(1.0, 2.5 * bend))) color = uContour.rgb;
  } else {
    vec3 n = normalize(vNormal);
    if (!gl_FrontFacing && uSurface.z > 0.5) n = -n;
    vec3 v = normalize(uEye - vWorld);
    float metallic = uSurface.x;
    float shininess = mix(8.0, 128.0, 1.0 - uSurface.y);
    float ndl = max(dot(n, uLightDirection), 0.0);
    vec3 ambient = mix(uGround, uSky, n.y * 0.5 + 0.5);
    if (uShadows) {
      ambient *= skyShadow(n);
      if (ndl > 0.0) ndl *= sunShadow(n);
    }
    vec3 h = normalize(uLightDirection + v);
    float spec = pow(max(dot(n, h), 0.0), shininess) * ndl * (1.0 - uSurface.y) * (1.0 - uSurface.y);
    vec3 f0 = mix(vec3(0.04), albedo.rgb, metallic);
    color = albedo.rgb * (1.0 - metallic * 0.8) * (ambient + uLightColor * ndl) + f0 * spec + uEmissiveUnlit.rgb;
  }
  color = pow(clamp(color, 0.0, 1.0), vec3(1.0 / 2.2));
  outColor = vec4(color * alpha, alpha);
}
`;
