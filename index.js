import init, { Renderer } from "./pkg/wasm.js";

var canvas = document.getElementById("fractal-canvas");
var canvas_context = canvas.getContext('2d');

canvas.width = 1024;
canvas.height = 1024;

init().then((wasm) => {
    const renderer = new Renderer();
    const buffer = renderer.render();

    const pixels = new Uint8ClampedArray(
        wasm.memory.buffer,
        buffer,
        1024 * 1024 * 4
    );

    const imageData = new ImageData(pixels, 1024, 1024);

    canvas_context.putImageData(imageData, 0, 0);
});