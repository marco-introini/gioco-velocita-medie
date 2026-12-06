"""Genera i due effetti WAV del quiz usando solo la libreria standard Python."""

import math
import struct
import wave
from pathlib import Path

SAMPLE_RATE = 22_050
ASSETS_DIR = Path(__file__).resolve().parent


def correct_chime(t: float) -> float:
    """Un arpeggio brillante di tre note, con un decadimento a campana."""
    value = 0.0
    notes = [
        (0.00, 1_046.50, 0.58),  # Do 6
        (0.09, 1_318.51, 0.48),  # Mi 6
        (0.18, 1_567.98, 0.42),  # Sol 6
    ]
    for start, frequency, amplitude in notes:
        local_time = t - start
        if local_time >= 0:
            attack = min(local_time / 0.008, 1.0)
            decay = math.exp(-5.0 * local_time)
            fundamental = math.sin(2.0 * math.pi * frequency * local_time)
            harmonic = 0.18 * math.sin(4.0 * math.pi * frequency * local_time)
            value += amplitude * attack * decay * (fundamental + harmonic)
    return value


def wrong_buzzer(t: float) -> float:
    """Un buzz chiaro e poco profondo, simile a quello dei quiz televisivi."""
    duration = 0.38
    # La frequenza scende da 520 a 440 Hz: molto più acuta del bum precedente.
    phase = 2.0 * math.pi * (520.0 * t - 40.0 * t * t / duration)
    tone = (
        math.sin(phase)
        + 0.38 * math.sin(2.0 * phase)
        + 0.16 * math.sin(3.0 * phase)
    )
    attack = 1.0 - math.exp(-120.0 * t)
    decay = math.exp(-2.8 * t)
    tremolo = 0.88 + 0.12 * math.sin(2.0 * math.pi * 18.0 * t)
    return 0.62 * attack * decay * tremolo * tone


def write_effect(filename: str, duration: float, sampler) -> None:
    sample_count = int(SAMPLE_RATE * duration)
    samples = [sampler(index / SAMPLE_RATE) for index in range(sample_count)]

    # Normalizza e sfuma gli ultimi 30 ms per evitare schiocchi.
    peak = max(max(abs(sample) for sample in samples), 0.001)
    gain = min(1.0, 0.82 / peak)
    fade_samples = int(0.03 * SAMPLE_RATE)
    pcm = []
    for index, sample in enumerate(samples):
        remaining = sample_count - index
        fade = min(remaining / fade_samples, 1.0)
        value = max(-1.0, min(1.0, sample * gain * fade))
        pcm.append(round(value * 32_767))

    output = ASSETS_DIR / filename
    with wave.open(str(output), "wb") as wav_file:
        wav_file.setnchannels(1)
        wav_file.setsampwidth(2)
        wav_file.setframerate(SAMPLE_RATE)
        wav_file.writeframes(struct.pack(f"<{len(pcm)}h", *pcm))


if __name__ == "__main__":
    write_effect("correct.wav", 0.70, correct_chime)
    write_effect("wrong.wav", 0.38, wrong_buzzer)
