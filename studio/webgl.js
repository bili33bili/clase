// Small WebGL2 sample runtime for the Studio. This is not yet a .cls compiler backend.
export function createCubeGeometry() {
  const faces = [
    [[-1,-1, 1],[1,0,0]], [[1,-1, 1],[1,0,0]], [[1,1, 1],[1,0,0]], [[-1,1, 1],[1,0,0]],
    [[1,-1,-1],[0,1,0]], [[-1,-1,-1],[0,1,0]], [[-1,1,-1],[0,1,0]], [[1,1,-1],[0,1,0]],
    [[-1,-1,-1],[0,0,1]], [[-1,-1, 1],[0,0,1]], [[-1,1, 1],[0,0,1]], [[-1,1,-1],[0,0,1]],
    [[1,-1, 1],[1,1,0]], [[1,-1,-1],[1,1,0]], [[1,1,-1],[1,1,0]], [[1,1, 1],[1,1,0]],
    [[-1,1, 1],[1,0,1]], [[1,1, 1],[1,0,1]], [[1,1,-1],[1,0,1]], [[-1,1,-1],[1,0,1]],
    [[-1,-1,-1],[0,1,1]], [[1,-1,-1],[0,1,1]], [[1,-1, 1],[0,1,1]], [[-1,-1, 1],[0,1,1]]
  ];
  const vertices = new Float32Array(faces.flatMap(face => [...face[0], ...face[1]]));
  const indices = new Uint16Array(Array.from({length:6},(_,f)=>{const b=f*4;return [b,b+1,b+2,b,b+2,b+3]}).flat());
  return { vertices, indices };
}
function perspective(fovy, aspect, near, far) {
  const f=1/Math.tan(fovy/2), nf=1/(near-far);
  return new Float32Array([f/aspect,0,0,0, 0,f,0,0, 0,0,(far+near)*nf,-1, 0,0,2*far*near*nf,0]);
}
function multiply(a,b) {
  const o=new Float32Array(16);
  for(let c=0;c<4;c++) for(let r=0;r<4;r++) o[c*4+r]=a[r]*b[c*4]+a[4+r]*b[c*4+1]+a[8+r]*b[c*4+2]+a[12+r]*b[c*4+3];
  return o;
}
function rotationX(a){const c=Math.cos(a),s=Math.sin(a);return new Float32Array([1,0,0,0,0,c,s,0,0,-s,c,0,0,0,0,1])}
function rotationY(a){const c=Math.cos(a),s=Math.sin(a);return new Float32Array([c,0,-s,0,0,1,0,0,s,0,c,0,0,0,0,1])}
function translation(z){const m=new Float32Array([1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]);m[14]=z;return m}
function shader(gl,type,source){const s=gl.createShader(type);gl.shaderSource(s,source);gl.compileShader(s);if(!gl.getShaderParameter(s,gl.COMPILE_STATUS)){const e=gl.getShaderInfoLog(s);gl.deleteShader(s);throw new Error(e||"Shader gagal dikompilasi")}return s}
export function startCubeDemo(canvas) {
  const gl=canvas.getContext("webgl2",{antialias:true,alpha:false});
  if(!gl) throw new Error("Browser/perangkat ini tidak menyediakan WebGL2.");
  const vs=shader(gl,gl.VERTEX_SHADER,`#version 300 es
  in vec3 aPosition; in vec3 aColor; uniform mat4 uMvp; out vec3 vColor;
  void main(){ gl_Position=uMvp*vec4(aPosition,1.0); vColor=aColor; }`);
  const fs=shader(gl,gl.FRAGMENT_SHADER,`#version 300 es
  precision mediump float; in vec3 vColor; out vec4 outColor;
  void main(){ outColor=vec4(vColor,1.0); }`);
  const program=gl.createProgram();gl.attachShader(program,vs);gl.attachShader(program,fs);gl.linkProgram(program);
  gl.deleteShader(vs);gl.deleteShader(fs);
  if(!gl.getProgramParameter(program,gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program)||"Program WebGL gagal ditautkan");
  const {vertices,indices}=createCubeGeometry(),vao=gl.createVertexArray(),vbo=gl.createBuffer(),ibo=gl.createBuffer();
  gl.bindVertexArray(vao);gl.bindBuffer(gl.ARRAY_BUFFER,vbo);gl.bufferData(gl.ARRAY_BUFFER,vertices,gl.STATIC_DRAW);
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER,ibo);gl.bufferData(gl.ELEMENT_ARRAY_BUFFER,indices,gl.STATIC_DRAW);
  const stride=24,pos=gl.getAttribLocation(program,"aPosition"),col=gl.getAttribLocation(program,"aColor");
  gl.enableVertexAttribArray(pos);gl.vertexAttribPointer(pos,3,gl.FLOAT,false,stride,0);
  gl.enableVertexAttribArray(col);gl.vertexAttribPointer(col,3,gl.FLOAT,false,stride,12);
  const loc=gl.getUniformLocation(program,"uMvp");gl.enable(gl.DEPTH_TEST);gl.enable(gl.CULL_FACE);
  let frame=0,started=performance.now(),alive=true;
  function draw(now){
    if(!alive)return;
    const w=Math.max(1,canvas.clientWidth),h=Math.max(1,canvas.clientHeight),dpr=Math.min(devicePixelRatio||1,2);
    const width=Math.floor(w*dpr),height=Math.floor(h*dpr);
    if(canvas.width!==width||canvas.height!==height){canvas.width=width;canvas.height=height}
    gl.viewport(0,0,width,height);gl.clearColor(.025,.055,.095,1);gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
    const t=(now-started)/1000,model=multiply(rotationY(t*.7),rotationX(t*.43));
    const mvp=multiply(perspective(Math.PI/4,width/height,.1,100),multiply(translation(-5),model));
    gl.useProgram(program);gl.bindVertexArray(vao);gl.uniformMatrix4fv(loc,false,mvp);gl.drawElements(gl.TRIANGLES,indices.length,gl.UNSIGNED_SHORT,0);
    frame=requestAnimationFrame(draw);
  }
  frame=requestAnimationFrame(draw);
  return ()=>{alive=false;cancelAnimationFrame(frame);gl.deleteBuffer(vbo);gl.deleteBuffer(ibo);gl.deleteVertexArray(vao);gl.deleteProgram(program)};
}
