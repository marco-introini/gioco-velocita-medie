# Scienze in gioco

Applicazione desktop in Rust per ripassare velocità e movimento nella terza media. La GUI è realizzata con **eframe/egui** e tutto il contenuto è disponibile offline.

## Avvio

È necessario avere [Rust installato](https://rustup.rs/). Dalla cartella del progetto:

```bash
cargo run
```

Per una versione ottimizzata:

```bash
cargo run --release
```

## Come si gioca

1. Scegli un argomento nella barra laterale e leggi definizione, formule, punti chiave ed esempio. Osserva l'animazione che mostra il movimento, i grafici oppure le frecce delle grandezze.
2. Avvia il quiz dell'argomento (3 domande) oppure il quiz misto (18 domande).
3. Seleziona una delle tre risposte. Puoi anche usare i tasti **1**, **2**, **3**.
4. Ascolta il **tin** delle risposte corrette o il **buzz da quiz** di quelle sbagliate, poi leggi la spiegazione e premi **Invio** oppure il pulsante per continuare.
5. Alla fine controlla punteggio, percentuale, serie di risposte corrette e revisione degli errori.

I suoni si possono attivare o disattivare con il pulsante nella barra laterale oppure con il tasto **M**. Se non è disponibile un dispositivo audio, il quiz continua a funzionare normalmente senza sonoro.

## Argomenti

- Velocità
- Accelerazione
- Movimento, traiettoria, spazio percorso e spostamento
- Moto rettilineo uniforme (MRU)
- Moto rettilineo uniformemente accelerato (MUA)
- Moto circolare e moto circolare uniforme

Le formule del MUA usano `t₀ = 0`; quelle del moto circolare con periodo e accelerazione centripeta si riferiscono al moto circolare uniforme.

## Controlli

```bash
cargo fmt --check
cargo test
cargo clippy -- -D warnings
```

## Struttura

- `src/main.rs`: finestra, navigazione, schermate e stato del gioco.
- `src/quiz.rs`: contenuti didattici, banca delle 18 domande e test sui dati.
- `src/audio.rs`: riproduzione non bloccante degli effetti e disattivazione dei suoni.
- `src/animations.rs`: animazioni didattiche per i sei argomenti.
- `assets/correct.wav` e `assets/wrong.wav`: effetti audio originali incorporati nell'eseguibile.
- `assets/generate_sounds.py`: generatore facoltativo dei WAV, non necessario per usare il gioco.

Non servono account, connessione di rete durante l'uso o servizi esterni. Su Linux, per compilare il supporto audio può essere necessario installare i file di sviluppo ALSA (per esempio `libasound2-dev` su Debian/Ubuntu).
