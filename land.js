// The open mountain for Heli Drop: square tiles that are fine up close and coarse far away, a patch of snow around the rider that really gets pressed down, the line you rode, and cloth.
import { O } from './engine.js?v=68b4a4fe';
const V = 33, SLOT = V * V * 16, SLOTS = 700, N = 192, M = 1024, L = 1024, REACH = 4.7, LINE = 6000;
const GROUND = `float woods(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3. - 2.*f); vec4 h = fract(sin(vec4(0., 1., 57., 58.) + i.x + i.y*57.)*437.585); return mix(mix(h.x, h.y, f.x), mix(h.z, h.w, f.x), f.y); }
uniform sampler2D S, R, D, Cut; uniform vec4 at, LA, LB, LW; uniform vec2 eye2; uniform float ey; in vec3 P, N, W; in vec2 q; in vec4 F; in float lit, wood; out vec4 o;
// how far this snow is below (or above) where it fell, in metres. Near the rider (w = 1) from the fine picture, sharp enough for the line one edge cuts
float snow(vec2 p, float w){ float c = w < 1. ? dot(textureLod(D, p/128., 0.).rg, vec2(-.95, .46)) : 0.; return w > 0. ? mix(c, textureLod(Cut, p/32., 0.).r, w) : c; }
// how far off the middle of a groomed run this bit of snow is (the same sum the engine uses)
float off_(vec4 l, float x, float s){ float c = (l.x + l.y*sin(s/173. + l.z) + .45*l.y*sin(s/71. + l.w))*smoothstep(0., 180., s); return x - mix(c, LW.z, smoothstep(2050., 2660., s)); }
void main(){ float m = length(P); vec3 v = P/m, n0 = normalize(N); vec2 rel = abs(P.xz - at.xy);
#ifdef HOLE
  if (max(rel.x, rel.y) < 10.3) discard;
#endif
  float sun = lit, open_ = 1. - .42*wood, deep = 0., near = 0.; vec4 A, B = vec4(.5, .5, .5, 0.), Z_ = texture(S, q.yx/64. + .4), Y_;                            // the farther away, the fewer pictures are read
#ifdef FAR
  Y_ = texture(R, q/128. + .7); A = Z_; vec2 e = (Z_.rg - .502)*exp(-m*.004) + (Y_.rg - .502)*.95*exp(-m*.001);
#else
  Y_ = texture(S, q/128. + .7); A = texture(R, q/16.); vec2 e = (Z_.rg - .502)*exp(-m*.004) + (Y_.rg - .502)*.95*exp(-m*.001) + (A.rg - .502)*.80*exp(-m*.012);
#ifdef TRACKS
  near = exp(-m*.05); B = texture(S, q.yx/4.); e += (B.rg - .502)*.70*near;
  { float far_ = max(rel.x, rel.y), k = 1. - smoothstep(54., 62., far_), w = 1. - smoothstep(11.5, 14.8, far_), s = mix(.125, .036, w); vec4 T = textureLod(D, q/128., 0.); sun *= 1. - T.b*k; open_ *= mix(1., T.a, k);
    if (k > 0. && T.r + T.g + textureLod(D, (q + vec2(.11, .05))/128., 0.).r > .001) { float h = snow(q, w), a = snow(q + vec2(s, 0.), w), b = snow(q - vec2(s, 0.), w), c = snow(q + vec2(0., s), w), d = snow(q - vec2(0., s), w); deep = clamp(-h/.95, 0., 1.)*k; vec2 g = vec2(a - b, c - d)/(2.*s); e = e*(1. - .75*min(deep*3., 1.)) - clamp(g, -2.8, 2.8)*k*.80;
      float hide = max(max(snow(q + L.xz*.07, w) - L.y*.07, snow(q + L.xz*.17, w) - L.y*.17), snow(q + L.xz*.38, w) - L.y*.38) - h; sun *= 1. - smoothstep(.004, mix(.10, .035, w), hide)*k;                                                       // the sunny side of a groove throws its shadow into it
      open_ *= (1. - min(deep*1.9, .62))*(1. - clamp((a + b + c + d)*.25 - h, 0., .05)*9.*k); } }                                                              // walls of a track shade its floor
#endif
#endif
  float groom = 0., cord = 0.; { vec2 w = P.xz + eye2; float s = -w.y; if (LW.x > 0. && s > 10. && s < 2810.) { float a = off_(LA, w.x, s), b = off_(LB, w.x, s), ga = 1. - smoothstep(LW.x - 2.5, LW.x + 1., abs(a)), gb = 1. - smoothstep(LW.y - 2.5, LW.y + 1., abs(b)); groom = max(ga, gb)*smoothstep(10., 40., s);
      if (groom > 0.) { float d = ga > gb ? a : b, fine = exp(-m*.045), coarse = exp(-m*.008); e *= 1. - .72*groom*(1. - deep); float wave = d*39.27; e.x += cos(wave)*.42*groom*fine*(1. - deep); cord = groom*(sin(wave)*.045*fine + sin(d*2.1)*.030*coarse)*(1. - deep); } } }
  float flat_ = smoothstep(.45, .76, n0.y); vec3 n = normalize(n0 + vec3(e.x, 0., e.y)*1.1*(.15 + .85*flat_));  /* pictures taken from above smear down a steep face, so they fade there */ float k = max(dot(n, L), 0.), back = max(dot(v, L), 0.); vec3 sky = mix(K[6].xyz, K[5].xyz, n.y*.5 + .5)*open_*(.86 + .28*A.b);
  vec3 c = SUN*(k*(.42 + .60*k) + .04)*sun + sky + W; back *= back; c += (SUN*.10 + K[4].xyz*.10)*back*back*sun*(.5 + A.b)*(1. - K[6].w*.6); c *= mix(.57 + .18*Z_.b + .10*Y_.b, .70, max(groom*.8, 1. - flat_)) + cord; c = mix(c, c*vec3(.70,.86,1.08), min(deep*2.4, .85));
  
#ifdef TRACKS
  float g = smoothstep(.80, 1., B.a)*step(.62, fract(B.r*61. + B.g*37. + dot(v, vec3(23., 31., 17.)))); c += (SUN*sun + sky*.5)*g*near*smoothstep(2., 5., m)*2.4;
#endif
 
  if (n0.y < .76) { float u = abs(n0.x) > abs(n0.z) ? q.y : q.x, h = P.y + ey; vec4 V = texture(R, vec2(u/16., h/15.)), U = texture(S, vec2(h/15., u/32.) + .37);      // a steep face is mapped by height, so it shows ledges, not smears
    float rock = smoothstep(.60, .47, n0.y + (V.b - .5)*.24 + (U.b - .5)*.20), r = .50 + .7*V.b + (U.b - .5)*.7 + (B.b - .5)*near*.5, lay = smoothstep(.52, .70, V.b*.55 + U.b*.6); float k0 = max(dot(n0, L), 0.); vec3 sky0 = mix(K[6].xyz, K[5].xyz, n0.y*.5 + .5)*open_, stone = vec3(.165,.155,.16)*r*(SUN*k0*sun*1.25 + sky0*1.15 + W), ledge = (SUN*(k0*(.42 + .60*k0) + .04)*sun + sky0 + W)*.64;
    c = mix(c, mix(stone, ledge, lay*smoothstep(.25, .52, n0.y)*.9), rock); }
  float far = wood*smoothstep(at.z*.62, at.z*.98, m); if (far > 0.) { float soft = smoothstep(400., 1500., m), t = smoothstep(.30, .72, wood + (Y_.b - .5)*2.6 + (Z_.b - .5)*1.4); /* far off, the same pictures over and over would show as a chequerboard, so use noise that never repeats */ if (soft > 0.) t = mix(t, smoothstep(.12, .95, wood + (woods(q/29.) - .5)*.75 + (woods(q/157.) - .5)*.55), soft); c = mix(c, vec3(.010,.032,.038)*(.5 + A.b)*SUN*(k*sun*.8 + .04) + sky*vec3(.050,.080,.095), t*min(far/max(wood, .05), 1.)*(.78 - .22*soft)); }                             // woods too far away to draw tree by tree
  o = vec4(tone(mix(c, F.rgb, F.a)), 0.); }`;

export function open({ gl, prog, buffer, layout, vaoOf, engine, bind, dense }) {
  const pool = buffer(gl.ARRAY_BUFFER, SLOT * SLOTS, gl.DYNAMIC_DRAW), quads = (n, Type = Uint16Array) => { const q = new Type((n - 1) * (n - 1) * 6); let o = 0; for (let j = 0; j < n - 1; j++) for (let i = 0; i < n - 1; i++) { const a = j * n + i, c = a + n; q.set([a, c, a + 1, a + 1, c, c + 1], o); o += 6; } return q; }, ix = quads(V), tileIx = buffer(gl.ELEMENT_ARRAY_BUFFER, ix), vaos = [];
  const vao = i => vaos[i] ??= vaoOf(() => { gl.bindBuffer(gl.ARRAY_BUFFER, pool); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, tileIx); layout([[0, 2, gl.FLOAT, false, i * SLOT], [1, 4, gl.BYTE, true, i * SLOT + 8], [2, 4, gl.BYTE, true, i * SLOT + 12]], 16); });
  const TILE = `layout(location=0) in vec2 y; layout(location=1) in vec4 n; layout(location=2) in vec4 c; uniform vec4 O; uniform vec2 E; uniform float reach; out vec3 P, N, W; out vec2 q; out vec4 F; out float lit, wood;
    void main(){ vec3 p = vec3(gl_VertexID%33, 0, gl_VertexID/33)*O.w/32.; p.y = y.x; p += O.xyz; float k = smoothstep(.70, .96, length(p)/(reach*O.w)); p.y += (y.y - y.x)*k; P = p; N = mix(n.xyz, c.xyz, k); lit = n.w; wood = max(c.w, 0.); q = p.xz + E; F = fogged(P); W = warm(P, normalize(N)); gl_Position = VP*vec4(P, 1); }`;
  const plain = prog(TILE, GROUND), distant = prog(TILE, '#define FAR\n' + GROUND), tracked = prog(TILE, '#define TRACKS\n' + GROUND), holed = prog(TILE, '#define TRACKS\n#define HOLE\n' + GROUND);
  // The patch: one point every 12 cm, pushed down by the board
  // On a computer there is a point every 6 cm, so the groove itself has a shape and not just a shading
  const patchIx = quads(N), patchVao = vaoOf(() => buffer(gl.ELEMENT_ARRAY_BUFFER, patchIx)), denseIx = dense ? quads(N * 2 - 1, Uint32Array) : null, denseVao = dense ? vaoOf(() => buffer(gl.ELEMENT_ARRAY_BUFFER, denseIx)) : null, tex = (w, fmt, filter) => { const t = gl.createTexture(); gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, t); gl.texStorage2D(gl.TEXTURE_2D, 1, fmt, w, w); for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, filter], [gl.TEXTURE_MAG_FILTER, filter], [gl.TEXTURE_WRAP_S, gl.REPEAT], [gl.TEXTURE_WRAP_T, gl.REPEAT]]) gl.texParameteri(gl.TEXTURE_2D, k, v); return t; }, heights = tex(N, gl.R32F, gl.NEAREST), map = tex(M, gl.RGBA8, gl.LINEAR), fine = tex(L, gl.R16F, gl.LINEAR);
  const PATCH = `uniform highp sampler2D T, D, Cut; uniform vec3 O; uniform ivec4 G; uniform vec2 E; uniform float sunny; out vec3 P, N, W; out vec2 q; out vec4 F; out float lit, wood; ivec2 ij; float H(int a, int b){ return texelFetch(T, (G.xy + clamp(ij + ivec2(a, b), 0, 191))%192, 0).r; }
    void main(){ 
#ifdef DENSE
      ivec2 id = ivec2(gl_VertexID%383, gl_VertexID/383), od = id&1; vec2 at = vec2(id)*.5; ij = id/2; float y = (H(0, 0) + H(od.x, 0) + H(0, od.y) + H(od.x, od.y))*.25 - O.z;
#else
      ij = ivec2(gl_VertexID%192, gl_VertexID/192); vec2 at = vec2(ij); float y = H(0, 0) - O.z;
#endif
      N = normalize(vec3(H(-5, 0) - H(5, 0), 1.25, H(0, -5) - H(0, 5))); vec2 b = abs(at - 95.5)*.125; q = vec2(O.x + at.x*.125, O.y + at.y*.125) + E;
#ifdef DENSE
      float down = (textureLod(Cut, (q + vec2(.031, .016))/32., 0.).r + textureLod(Cut, (q + vec2(-.016, .031))/32., 0.).r + textureLod(Cut, (q - vec2(.031, .016))/32., 0.).r + textureLod(Cut, (q - vec2(-.016, .031))/32., 0.).r)*.25;
#else
      vec4 K_ = textureLod(D, (vec2(G.zw) + at)/1024., 0.); float down = K_.g*.46 - K_.r*.95;
#endif
      y += down*(1. - smoothstep(6.5, 10.6, max(b.x, b.y))) - smoothstep(10.4, 11.8, max(b.x, b.y))*.30; P = vec3(O.x + at.x*.125, y, O.y + at.y*.125); lit = sunny; wood = 0.; F = fogged(P); W = warm(P, N); gl_Position = VP*vec4(P, 1); }`, patch = prog(PATCH, '#define TRACKS\n' + GROUND), fancy = dense ? prog('#define DENSE\n' + PATCH, '#define TRACKS\n' + GROUND) : null;
  // The whole line, top to bottom
  const lineBuf = buffer(gl.ARRAY_BUFFER, LINE * 48, gl.DYNAMIC_DRAW), lineVao = vaoOf(() => { gl.bindBuffer(gl.ARRAY_BUFFER, lineBuf); layout([[0, 3, gl.FLOAT, false, 0], [1, 2, gl.FLOAT, false, 12], [2, 1, gl.FLOAT, false, 20]], 24); });
  const line = prog(`layout(location=0) in vec3 p; layout(location=1) in vec2 d; layout(location=2) in float a; uniform vec3 E; uniform vec2 k; out float s, b; void main(){ vec3 P = p - E; float m = length(P), w = m*k.y; vec2 e = d*max(1., w/max(length(d), .01)); P.xz += e; P.y += .15 + m*.0012; s = float(gl_VertexID & 1)*2. - 1.; b = k.x > .5 ? max(min(a*3., 1.), .55)*smoothstep(25., 110., m) : min(a*1.6, .75)*smoothstep(46., 60., m)*smoothstep(1600., 700., m); gl_Position = VP*vec4(P, 1); gl_Position.z -= .0030*gl_Position.w; }`,
    `uniform vec2 k; in float s, b; out vec4 o; void main(){ float a = b*smoothstep(1., .45, abs(s)); vec3 c = k.x > .5 ? vec3(.86, .13, .08) : tone(K[5].xyz*.46); o = vec4(c*a, a); }`);

  let first = true, sent = 0;
  function upload() { const k = engine.made(); gl.bindBuffer(gl.ARRAY_BUFFER, pool); gl.bufferSubData(gl.ARRAY_BUFFER, k * SLOT, engine.view('tile', V * V * 4)); return true; }
  function fresh() { first = true; sent = 0; }
  function pull(out) {                                 // only the squares of snow that changed since the last frame
    let k = O.rects; const send = (t, w, name, n, comps, fmt, type, Type) => { if (!n && !first) return; gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, t); const px = engine.view(name, w * w * comps, Type); if (first) gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, w, w, fmt, type, px); else { gl.pixelStorei(gl.UNPACK_ROW_LENGTH, w); for (let i = 0; i < n; i++) { const [x, y, a, b] = out.subarray(k + i * 4, k + i * 4 + 4); gl.texSubImage2D(gl.TEXTURE_2D, 0, x, y, a, b, fmt, type, px, (y * w + x) * comps); } gl.pixelStorei(gl.UNPACK_ROW_LENGTH, 0); } };
    const [a, b] = [out[O.rectN], out[O.rectN + 1]]; send(heights, N, 'ground', a, 1, gl.RED, gl.FLOAT, Float32Array); k += a * 4; send(map, M, 'map', b, 4, gl.RGBA, gl.UNSIGNED_BYTE, Uint8Array); k += b * 4; send(fine, L, 'fine', out[O.fineN], 1, gl.RED, gl.FLOAT, Float32Array); first = false; gl.activeTexture(gl.TEXTURE0);
  }
  function lanes(p, out) { const a = O.lanes; gl.uniform4f(p.LA, out[a], out[a + 1], out[a + 2], out[a + 3]); gl.uniform4f(p.LB, out[a + 4], out[a + 5], out[a + 6], out[a + 7]); gl.uniform4f(p.LW, out[a + 8], out[a + 9], out[a + 10], 0); gl.uniform1f(p.ey, out[125]); gl.uniform2f(p.eye2, out[O.drift + 11], out[O.drift + 13]); }
  function draw(out, far, reach, plainly) {
    pull(out); const n = out[O.tiles], list = engine.view('tiles', n * 6), d = O.drift, close = out[d + 10] > 0, E = [out[d + 4], out[d + 5]], mid = [out[d] + 12, out[d + 1] + 12]; bind(2, map); bind(4, fine);
    for (const [p, kind] of [[holed, 2], [tracked, 1], [plain, 0], [distant, 3]]) { gl.useProgram(p.p); gl.uniform2f(p.E, ...E); gl.uniform1f(p.reach, reach); gl.uniform4f(p.at, kind === 2 ? mid[0] : out[d + 6], kind === 2 ? mid[1] : out[d + 7], far, 0); lanes(p, out); for (let i = 0; i < n; i++) { const q = i * 6; if (list[q + 5] !== kind) continue; gl.uniform4f(p.O, list[q + 2], list[q + 3], list[q + 4], list[q + 1]); gl.bindVertexArray(vao(list[q])); gl.drawElements(gl.TRIANGLES, ix.length, gl.UNSIGNED_SHORT, 0); } }
    if (close) { const many = dense && !plainly, p = many ? fancy : patch; bind(1, heights); gl.useProgram(p.p); lanes(p, out); gl.uniform3f(p.O, out[d], out[d + 1], out[d + 12]); gl.uniform4i(p.G, out[d + 2], out[d + 3], out[d + 8], out[d + 9]); gl.uniform2f(p.E, ...E); gl.uniform4f(p.at, out[d + 6], out[d + 7], far, 0); gl.uniform1f(p.sunny, out[O.lit]); gl.bindVertexArray(many ? denseVao : patchVao); gl.drawElements(gl.TRIANGLES, many ? denseIx.length : patchIx.length, many ? gl.UNSIGNED_INT : gl.UNSIGNED_SHORT, 0); }
  }
  function ridden(out, show, px) { const n = out[O.lineN], from = Math.min(sent, n); if (n > from) { sent = n; gl.bindBuffer(gl.ARRAY_BUFFER, lineBuf); gl.bufferSubData(gl.ARRAY_BUFFER, from * 48, engine.view('line', n * 12).subarray(from * 12)); } if (n < 2) return; const d = O.drift; gl.useProgram(line.p); gl.uniform3f(line.E, out[d + 11], out[d + 12], out[d + 13]); gl.uniform2f(line.k, show ? 1 : 0, px); gl.bindVertexArray(lineVao); gl.drawArrays(gl.TRIANGLE_STRIP, 0, n * 2); }
  return { upload, fresh, draw, ridden };
}
