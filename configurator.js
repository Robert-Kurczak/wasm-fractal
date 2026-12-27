export class Configurator {
    constructor(renderer) {
        this.renderer = renderer;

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
};

export default Configurator;