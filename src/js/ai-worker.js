import { pipeline, env, cos_sim } from '@xenova/transformers';

// Configure environment to ONLY use locally packaged models and WASM
env.allowRemoteModels = false;
env.allowLocalModels = true;
env.localModelPath = '/models/';
env.backends.onnx.wasm.wasmPaths = '/wasm/';

class PipelineSingleton {
    static extraction_task = 'feature-extraction';
    static extraction_model = 'Xenova/all-MiniLM-L6-v2';
    static extraction_instance = null;
    static unloadTimeout = null;

    static async getExtractionInstance(progress_callback = null) {
        if (this.unloadTimeout) {
            clearTimeout(this.unloadTimeout);
            this.unloadTimeout = null;
        }

        if (this.extraction_instance === null) {
            this.extraction_instance = pipeline(this.extraction_task, this.extraction_model, { progress_callback });
        }
        return this.extraction_instance;
    }

    static scheduleUnload() {
        if (this.unloadTimeout) {
            clearTimeout(this.unloadTimeout);
        }
        // Auto-unload after 10 seconds of inactivity
        this.unloadTimeout = setTimeout(async () => {
            if (this.extraction_instance) {
                const instance = await this.extraction_instance;
                if (instance && instance.dispose) {
                    try {
                        await instance.dispose();
                    } catch (e) {
                        console.error("Failed to dispose pipeline", e);
                    }
                }
                this.extraction_instance = null;
            }
        }, 10000);
    }
}

self.addEventListener('message', async (event) => {
    const { type, payload } = event.data;

    const progress_callback = (data) => {
        self.postMessage({ type: 'progress', data });
    };

    if (type === 'embed') {
        const { query, results } = payload;
        try {
            const extractor = await PipelineSingleton.getExtractionInstance(progress_callback);
            
            const queryOutput = await extractor(query, { pooling: 'mean', normalize: true });
            
            const resultTexts = results.map(r => `${r.name} ${r.path || ''}`);
            const resultsOutput = await extractor(resultTexts, { pooling: 'mean', normalize: true });
            
            const similarities = [];
            for (let i = 0; i < results.length; ++i) {
                const sim = cos_sim(queryOutput.data, resultsOutput[i].data);
                similarities.push({ index: i, score: sim });
            }
            
            similarities.sort((a, b) => b.score - a.score);
            self.postMessage({ type: 'embed-complete', sortedIndices: similarities.map(s => s.index) });
            
            PipelineSingleton.scheduleUnload();
        } catch (err) {
            self.postMessage({ type: 'error', error: err.message });
            PipelineSingleton.scheduleUnload();
        }
    } 
});
