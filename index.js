import init, { Renderer } from "./pkg/wasm.js";
import Configurator from "./configurator.js"

init().then((wasmHandle) => {
    const renderer = new Renderer();
    window.configurator = new Configurator(wasmHandle, renderer);
    window.configurator.init();
});