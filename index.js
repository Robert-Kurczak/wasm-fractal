import init, { Renderer } from "./pkg/wasm.js";

var canvas = document.getElementById("fractal-canvas");
var canvas_context = canvas.getContext("2d");

function rerender_canvas(wasm, renderer) {
    const buffer = renderer.render();

    const widthPx = renderer.get_resolution_width();
    const heightPx = renderer.get_resolution_height();
    const color_channels = 4;

    canvas.width = widthPx;
    canvas.height = heightPx;

    const pixels = new Uint8ClampedArray(
        wasm.memory.buffer,
        buffer,
        widthPx * heightPx * color_channels
    );

    const imageData = new ImageData(pixels, widthPx, heightPx);

    canvas_context.putImageData(imageData, 0, 0);
}

init().then((wasm) => {
    const renderer = new Renderer();
    rerender_canvas(wasm, renderer);
});