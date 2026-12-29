export class Configurator {
    constructor(wasmHandle, renderer) {
        this.wasmHandle = wasmHandle;
        this.renderer = renderer;

        this.fractalCanvas = document.getElementById("fractal-canvas");
        this.fractalCanvasContext = this.fractalCanvas.getContext("2d")

        this.renderTimeDisplay = document.getElementById("render-time-display");
        this.fpsDisplay = document.getElementById("fps-display");

        this.realStartInput = document.getElementById("real-start-input");
        this.realEndInput = document.getElementById("real-end-input");
        this.imaginaryStartInput = document.getElementById("imaginary-start-input");
        this.imaginaryEndInput = document.getElementById("imaginary-end-input");
        this.resolutionWidthInput = document.getElementById("resolution-width-input");
        this.resolutionHeightInput = document.getElementById("resolution-height-input");
        this.maxIterationsInput = document.getElementById("max-iterations-input");
        this.colorInput = document.getElementById("color-input");
        this.resetButton = document.getElementById("reset-button");
    }

    init() {
        this.attachHandlers();

        this.updateAll();
        this.rerenderCanvas();
    }

    rerenderCanvas() {
        const startTime = performance.now()
        const buffer = this.renderer.render();
        const endTime = performance.now()

        const widthPx = this.renderer.get_resolution_width();
        const heightPx = this.renderer.get_resolution_height();
        const color_channels = 4;

        this.fractalCanvas.width = widthPx;
        this.fractalCanvas.height = heightPx;

        const pixels = new Uint8ClampedArray(
            this.wasmHandle.memory.buffer,
            buffer,
            widthPx * heightPx * color_channels
        );

        const imageData = new ImageData(pixels, widthPx, heightPx);

        this.fractalCanvasContext.putImageData(imageData, 0, 0);

        this.updateDisplays(endTime - startTime);
    }

    updateRealStart() {
        this.realStartInput.value = this.renderer.get_real_start();
    }

    updateRealEnd() {
        this.realEndInput.value = this.renderer.get_real_end();
    }

    updateImaginaryStart() {
        this.imaginaryStartInput.value = this.renderer.get_imaginary_start();
    }

    updateImaginaryEnd() {
        this.imaginaryEndInput.value = this.renderer.get_imaginary_end();
    }

    updateResolutionWidth() {
        this.resolutionWidthInput.value = this.renderer.get_resolution_width();
    }

    updateResolutionHeight() {
        this.resolutionHeightInput.value = this.renderer.get_resolution_height();
    }

    updateMaxIterations() {
        this.maxIterationsInput.value = this.renderer.get_max_iterations();
    }

    updateColor() {
        this.colorInput.value = this.renderer.get_color_rgb();
    }

    updateAll() {
        this.updateRealStart();
        this.updateRealEnd();
        this.updateImaginaryStart();
        this.updateImaginaryEnd();
        this.updateResolutionWidth();
        this.updateResolutionHeight();
        this.updateMaxIterations();
        this.updateColor();
    }

    updateDisplays(renderMillis) {
        this.renderTimeDisplay.innerText = "Render time: " + renderMillis + " ms";
        this.fpsDisplay.innerText = "FPS: " + Math.floor(1000 / renderMillis);
    }

    handleRealStartUpdate(event) {
        const value = parseFloat(event.target.value);

        this.renderer.set_real_start(value);
        this.updateRealStart();

        this.rerenderCanvas();
    }

    handleRealEndUpdate(event) {
        const value = parseFloat(event.target.value);

        this.renderer.set_real_end(value);
        this.updateRealEnd();

        this.rerenderCanvas();
    }

    handleImaginaryStartUpdate(event) {
        const value = parseFloat(event.target.value);

        this.renderer.set_imaginary_start(value);
        this.updateImaginaryStart();

        this.rerenderCanvas();
    }

    handleImaginaryEndUpdate(event) {
        const value = parseFloat(event.target.value);

        this.renderer.set_imaginary_end(value);
        this.updateImaginaryEnd();

        this.rerenderCanvas();
    }

    handleResolutionWidthUpdate(event) {
        const value = parseInt(event.target.value);

        this.renderer.set_resolution_width(value);
        this.updateResolutionWidth();

        this.rerenderCanvas();
    }

    handleResolutionHeightUpdate(event) {
        const value = parseInt(event.target.value);

        this.renderer.set_resolution_height(value);
        this.updateResolutionHeight();

        this.rerenderCanvas();
    }

    handleMaxIterationsUpdate(event) {
        const value = parseInt(event.target.value);

        this.renderer.set_max_iterations(value);
        this.updateMaxIterations();

        this.rerenderCanvas();
    }

    handleColorInput(event) {
        const value = event.target.value;

        this.renderer.set_color_rgb(value);
        this.updateColor();

        this.rerenderCanvas();
    }

    handleResetClicked() {
        this.renderer.reset_params();

        this.updateAll();
        this.rerenderCanvas();
    }

    attachHandlers() {
        this.realStartInput.addEventListener(
            "change",
            (event) => { this.handleRealStartUpdate(event); }
        );

        this.realEndInput.addEventListener(
            "change",
            (event) => { this.handleRealEndUpdate(event); }
        );

        this.imaginaryStartInput.addEventListener(
            "change",
            (event) => { this.handleImaginaryStartUpdate(event); }
        );

        this.imaginaryEndInput.addEventListener(
            "change",
            (event) => { this.handleImaginaryEndUpdate(event); }
        );

        this.resolutionWidthInput.addEventListener(
            "change",
            (event) => { this.handleResolutionWidthUpdate(event); }
        );

        this.resolutionHeightInput.addEventListener(
            "change",
            (event) => { this.handleResolutionHeightUpdate(event); }
        );

        this.maxIterationsInput.addEventListener(
            "change",
            (event) => { this.handleMaxIterationsUpdate(event); }
        );

        this.colorInput.addEventListener(
            "change",
            (event) => { this.handleColorInput(event); }
        );

        this.resetButton.addEventListener(
            "click",
            () => { this.handleResetClicked(); }
        );
    }
};

export default Configurator;