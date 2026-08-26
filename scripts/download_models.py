import os
import urllib.request
import json
import ssl

ssl._create_default_https_context = ssl._create_unverified_context

BASE_URL = "https://huggingface.co/{repo}/resolve/main/{filename}"
MODELS_DIR = os.path.join("src", "models")

MODELS = {
    "Xenova/all-MiniLM-L6-v2": [
        "config.json",
        "tokenizer.json",
        "tokenizer_config.json",
        "vocab.txt",
        "special_tokens_map.json",
        "onnx/model_quantized.onnx"
    ]
}

def download_file(url, output_path):
    os.makedirs(os.path.dirname(output_path), exist_ok=True)
    if os.path.exists(output_path):
        print(f"Skipping {output_path} (already exists)")
        return
    
    print(f"Downloading {url} -> {output_path}")
    try:
        urllib.request.urlretrieve(url, output_path)
    except Exception as e:
        print(f"Error downloading {url}: {e}")
        exit(1)

def main():
    os.makedirs(MODELS_DIR, exist_ok=True)
    
    for repo, files in MODELS.items():
        for filename in files:
            url = BASE_URL.format(repo=repo, filename=filename)
            output_path = os.path.join(MODELS_DIR, repo, filename)
            download_file(url, output_path)
            
    print("All models downloaded successfully.")

if __name__ == "__main__":
    main()
