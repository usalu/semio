"""🎙️ Speaking process of the offline voice: loads the model once and writes one WAV per JSON line ``{"text", "path"}``.

It runs in its own environment below ``⚡️cache/voice`` and answers every line with ``{"path"}`` or ``{"error"}``.

https://github.com/OHF-Voice/piper1-gpl
https://huggingface.co/rhasspy/piper-voices/tree/main/de/de_DE/thorsten/high
"""

import json
import sys
import wave


def main() -> None:
    from piper_tts import PiperVoice, SynthesisConfig

    model, settings = sys.argv[1], json.loads(sys.argv[2])
    voice, config = PiperVoice.load(model), SynthesisConfig(**settings)
    for line in sys.stdin:
        request = json.loads(line)
        try:
            with wave.open(request["path"], "wb") as audio:
                voice.synthesize_wav(request["text"], audio, syn_config=config)
            answer = {"path": request["path"]}
        except Exception as error:
            answer = {"error": f"{type(error).__name__}: {error}"}
        print(json.dumps(answer), flush=True)


if __name__ == "__main__":
    main()
