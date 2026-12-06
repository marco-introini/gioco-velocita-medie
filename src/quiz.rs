#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Topic {
    Speed,
    Acceleration,
    Motion,
    UniformRectilinear,
    UniformlyAccelerated,
    Circular,
}

impl Topic {
    pub const ALL: [Self; 6] = [
        Self::Speed,
        Self::Acceleration,
        Self::Motion,
        Self::UniformRectilinear,
        Self::UniformlyAccelerated,
        Self::Circular,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Speed => "Velocità",
            Self::Acceleration => "Accelerazione",
            Self::Motion => "Movimento",
            Self::UniformRectilinear => "Moto rettilineo uniforme",
            Self::UniformlyAccelerated => "Moto uniformemente accelerato",
            Self::Circular => "Moto circolare",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::Speed => "Quanto rapidamente cambia la posizione di un corpo",
            Self::Acceleration => "Come cambia la velocità nel tempo",
            Self::Motion => "Posizione, traiettoria e sistemi di riferimento",
            Self::UniformRectilinear => "Traiettoria rettilinea e velocità costante",
            Self::UniformlyAccelerated => "Traiettoria rettilinea e accelerazione costante",
            Self::Circular => "Un movimento lungo una circonferenza",
        }
    }

    pub fn theory(self) -> Theory {
        match self {
            Self::Speed => SPEED_THEORY,
            Self::Acceleration => ACCELERATION_THEORY,
            Self::Motion => MOTION_THEORY,
            Self::UniformRectilinear => UNIFORM_RECTILINEAR_THEORY,
            Self::UniformlyAccelerated => UNIFORMLY_ACCELERATED_THEORY,
            Self::Circular => CIRCULAR_THEORY,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Formula {
    pub expression: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy)]
pub struct Theory {
    pub definition: &'static str,
    pub formulas: &'static [Formula],
    pub key_points: &'static [&'static str],
    pub example: &'static str,
}

#[derive(Clone, Copy)]
pub struct Question {
    pub topic: Topic,
    pub prompt: &'static str,
    pub options: [&'static str; 3],
    pub correct: usize,
    pub explanation: &'static str,
}

const SPEED_THEORY: Theory = Theory {
    definition: "La velocità descrive quanto rapidamente un corpo cambia posizione. La velocità media si calcola dividendo lo spazio percorso per il tempo impiegato.",
    formulas: &[
        Formula {
            expression: "v = Δs / Δt",
            description: "Velocità media: Δs è lo spazio percorso e Δt il tempo impiegato. L'unità SI è il metro al secondo (m/s).",
        },
        Formula {
            expression: "Δs = v · Δt",
            description: "Spazio percorso a velocità costante.",
        },
        Formula {
            expression: "1 m/s = 3,6 km/h",
            description: "Per convertire km/h in m/s dividi per 3,6; per il passaggio inverso moltiplica per 3,6.",
        },
    ],
    key_points: &[
        "La velocità media riguarda un intero intervallo di tempo; quella istantanea riguarda un singolo istante.",
        "Nel linguaggio scientifico la velocità è un vettore: ha modulo, direzione e verso. Nei calcoli di questo quiz consideriamo soprattutto il modulo.",
        "Controlla sempre che spazio e tempo siano espressi in unità coerenti prima di fare il calcolo.",
    ],
    example: "Un ciclista percorre 150 m in 30 s: v = 150 m / 30 s = 5 m/s.",
};

const ACCELERATION_THEORY: Theory = Theory {
    definition: "L'accelerazione misura quanto rapidamente cambia la velocità. In un moto rettilineo si calcola dividendo la variazione di velocità per l'intervallo di tempo.",
    formulas: &[
        Formula {
            expression: "a = Δv / Δt",
            description: "Accelerazione media. L'unità SI è il metro al secondo quadrato (m/s²).",
        },
        Formula {
            expression: "Δv = v_f − v_i",
            description: "Variazione di velocità: valore finale meno valore iniziale.",
        },
        Formula {
            expression: "Δv = a · Δt",
            description: "Variazione di velocità quando l'accelerazione è costante.",
        },
    ],
    key_points: &[
        "Un'accelerazione di 2 m/s² significa che, nel moto rettilineo, la velocità cambia di 2 m/s ogni secondo.",
        "L'accelerazione è legata alla variazione del vettore velocità: può cambiare il modulo, la direzione o entrambi.",
        "Se un corpo che avanza nel verso positivo rallenta, la sua accelerazione ha segno negativo.",
    ],
    example: "Un'auto passa da 4 m/s a 16 m/s in 6 s: a = (16 − 4) m/s / 6 s = 2 m/s².",
};

const MOTION_THEORY: Theory = Theory {
    definition: "Un corpo è in movimento quando la sua posizione cambia nel tempo rispetto a un sistema di riferimento. Movimento e quiete sono quindi concetti relativi al riferimento scelto.",
    formulas: &[
        Formula {
            expression: "Δx = x_f − x_i",
            description: "Spostamento lungo una retta orientata: posizione finale meno posizione iniziale.",
        },
        Formula {
            expression: "d ≥ |Δx|",
            description: "Lo spazio percorso d è la lunghezza della traiettoria; lo spostamento Δx collega posizione iniziale e finale.",
        },
    ],
    key_points: &[
        "La traiettoria è l'insieme delle posizioni occupate dal corpo: può essere rettilinea, circolare o curvilinea.",
        "Lo spazio percorso tiene conto di tutto il cammino; lo spostamento dipende solo dai punti iniziale e finale.",
        "Un passeggero è fermo rispetto al treno, ma in movimento rispetto alla stazione.",
    ],
    example: "Se vai avanti di 100 m e torni indietro di 30 m, percorri 130 m, ma il tuo spostamento è 70 m nella direzione iniziale.",
};

const UNIFORM_RECTILINEAR_THEORY: Theory = Theory {
    definition: "Il moto rettilineo uniforme (MRU) avviene lungo una retta con velocità costante. Il corpo percorre spazi uguali in intervalli di tempo uguali.",
    formulas: &[
        Formula {
            expression: "v = costante     a = 0",
            description: "La velocità non cambia e l'accelerazione è nulla.",
        },
        Formula {
            expression: "s = s₀ + v · t",
            description: "Legge oraria con t₀ = 0: s₀ è la posizione iniziale e s la posizione all'istante t.",
        },
        Formula {
            expression: "Δs = v · Δt",
            description: "Relazione tra spazio percorso e intervallo di tempo.",
        },
    ],
    key_points: &[
        "Nel grafico spazio-tempo il MRU è rappresentato da una retta; la sua pendenza indica la velocità.",
        "Una retta orizzontale nel grafico spazio-tempo indica posizione costante e velocità nulla.",
        "Nel grafico velocità-tempo il MRU è una retta orizzontale.",
    ],
    example: "A 4 m/s per 12 s, un corpo percorre Δs = 4 m/s · 12 s = 48 m.",
};

const UNIFORMLY_ACCELERATED_THEORY: Theory = Theory {
    definition: "Il moto rettilineo uniformemente accelerato (MUA) avviene lungo una retta con accelerazione costante. La velocità cambia della stessa quantità in intervalli di tempo uguali.",
    formulas: &[
        Formula {
            expression: "a = costante",
            description: "L'accelerazione non cambia; se è diversa da zero, la velocità non è costante.",
        },
        Formula {
            expression: "v = v₀ + a · t",
            description: "Velocità all'istante t, partendo con velocità iniziale v₀ all'istante t = 0.",
        },
        Formula {
            expression: "s = s₀ + v₀ · t + ½ · a · t²",
            description: "Legge oraria con t₀ = 0. Se il corpo parte da fermo, v₀ = 0.",
        },
    ],
    key_points: &[
        "Nel grafico velocità-tempo il MUA è rappresentato da una retta; la sua pendenza è l'accelerazione.",
        "Se il corpo parte da fermo e da s₀ = 0: v = a · t e s = ½ · a · t².",
        "Accelerazione costante non significa velocità costante: sono due grandezze diverse.",
    ],
    example: "Partendo da fermo con a = 2 m/s², dopo 5 s: v = 10 m/s e s = ½ · 2 · 5² = 25 m.",
};

const CIRCULAR_THEORY: Theory = Theory {
    definition: "Nel moto circolare la traiettoria è una circonferenza. È uniforme quando il modulo della velocità è costante, ma la direzione del vettore velocità cambia continuamente.",
    formulas: &[
        Formula {
            expression: "v = 2πr / T",
            description: "Nel moto circolare uniforme: circonferenza divisa dal periodo T, cioè dal tempo di un giro completo.",
        },
        Formula {
            expression: "a_c = v² / r",
            description: "Accelerazione centripeta nel moto circolare uniforme: è diretta verso il centro.",
        },
        Formula {
            expression: "T = 1 / f",
            description: "Periodo e frequenza: la frequenza f indica il numero di giri al secondo e si misura in hertz (Hz).",
        },
    ],
    key_points: &[
        "Il vettore velocità istantanea è tangente alla circonferenza in ogni punto.",
        "Anche se il modulo della velocità è costante, esiste un'accelerazione perché cambia la direzione della velocità.",
        "L'accelerazione centripeta punta verso il centro, non verso l'esterno.",
    ],
    example: "Con r = 2 m e T = 4 s: v = 2π · 2 m / 4 s = π m/s ≈ 3,14 m/s.",
};

// Le domande sono intercalate per argomento: il quiz misto alterna i sei temi.
pub const QUESTIONS: [Question; 18] = [
    Question {
        topic: Topic::Speed,
        prompt: "Un ciclista percorre 150 m in 30 s. Qual è la sua velocità media?",
        options: ["0,2 m/s", "5 m/s", "4 500 m/s"],
        correct: 1,
        explanation: "Uso v = Δs / Δt: 150 m / 30 s = 5 m/s.",
    },
    Question {
        topic: Topic::Acceleration,
        prompt: "Che cosa misura l'accelerazione?",
        options: [
            "Quanto rapidamente cambia la velocità",
            "La lunghezza della traiettoria",
            "Solo il tempo necessario a fermarsi",
        ],
        correct: 0,
        explanation: "L'accelerazione è il rapporto tra la variazione di velocità e il tempo in cui avviene: a = Δv / Δt.",
    },
    Question {
        topic: Topic::Motion,
        prompt: "Che cos'è la traiettoria di un corpo?",
        options: [
            "Il tempo totale del movimento",
            "La sua velocità massima",
            "L'insieme delle posizioni occupate durante il moto",
        ],
        correct: 2,
        explanation: "La traiettoria è il cammino geometrico seguito dal corpo; può essere, per esempio, rettilinea o circolare.",
    },
    Question {
        topic: Topic::UniformRectilinear,
        prompt: "Quali caratteristiche ha il moto rettilineo uniforme?",
        options: [
            "Traiettoria curva e velocità costante",
            "Traiettoria rettilinea e velocità costante",
            "Traiettoria rettilinea e accelerazione costante non nulla",
        ],
        correct: 1,
        explanation: "Nel MRU la traiettoria è una retta, la velocità è costante e l'accelerazione è zero.",
    },
    Question {
        topic: Topic::UniformlyAccelerated,
        prompt: "Nel moto rettilineo uniformemente accelerato, quale grandezza rimane costante?",
        options: [
            "L'accelerazione",
            "La velocità",
            "Lo spazio percorso ogni secondo",
        ],
        correct: 0,
        explanation: "Nel MUA è costante l'accelerazione. Se è diversa da zero, la velocità cambia e gli spazi percorsi in tempi uguali non sono uguali.",
    },
    Question {
        topic: Topic::Circular,
        prompt: "Nel moto circolare uniforme il modulo della velocità è costante. Perché esiste comunque un'accelerazione?",
        options: [
            "Perché il raggio aumenta a ogni giro",
            "Perché il periodo diventa zero",
            "Perché cambia la direzione del vettore velocità",
        ],
        correct: 2,
        explanation: "Il vettore velocità cambia direzione continuamente restando tangente alla circonferenza; questa variazione implica un'accelerazione centripeta.",
    },
    Question {
        topic: Topic::Speed,
        prompt: "Qual è l'unità di misura della velocità nel Sistema Internazionale?",
        options: ["m/s", "km/h", "m/s²"],
        correct: 0,
        explanation: "Nel SI lo spazio si misura in metri e il tempo in secondi, quindi la velocità si misura in m/s. Anche km/h è un'unità di velocità, ma non è quella SI.",
    },
    Question {
        topic: Topic::Acceleration,
        prompt: "La velocità di un'auto passa da 4 m/s a 16 m/s in 6 s. Qual è la sua accelerazione media?",
        options: ["0,5 m/s²", "12 m/s²", "2 m/s²"],
        correct: 2,
        explanation: "Δv = 16 − 4 = 12 m/s. Quindi a = Δv / Δt = 12 / 6 = 2 m/s².",
    },
    Question {
        topic: Topic::Motion,
        prompt: "Vai avanti di 100 m lungo una retta e poi torni indietro di 30 m. Quanto valgono spazio percorso e spostamento?",
        options: [
            "70 m e 130 m",
            "130 m e 70 m nel verso iniziale",
            "100 m e 30 m",
        ],
        correct: 1,
        explanation: "Lo spazio percorso è 100 + 30 = 130 m. Lo spostamento è 100 − 30 = 70 m nel verso del primo tratto.",
    },
    Question {
        topic: Topic::UniformRectilinear,
        prompt: "Un corpo in MRU viaggia a 4 m/s per 12 s. Quanto spazio percorre?",
        options: ["48 m", "3 m", "16 m"],
        correct: 0,
        explanation: "Nel MRU Δs = v · Δt, quindi Δs = 4 m/s · 12 s = 48 m.",
    },
    Question {
        topic: Topic::UniformlyAccelerated,
        prompt: "Un corpo parte da fermo con accelerazione costante di 3 m/s². Qual è la sua velocità dopo 4 s?",
        options: ["7 m/s", "12 m/s", "24 m/s"],
        correct: 1,
        explanation: "Partendo da fermo v₀ = 0, quindi v = v₀ + a · t = 0 + 3 · 4 = 12 m/s.",
    },
    Question {
        topic: Topic::Circular,
        prompt: "Verso dove è diretta l'accelerazione centripeta?",
        options: [
            "Verso l'esterno della circonferenza",
            "Lungo la tangente alla circonferenza",
            "Verso il centro della circonferenza",
        ],
        correct: 2,
        explanation: "Centripeta significa «che tende verso il centro». La velocità, invece, è tangente alla circonferenza.",
    },
    Question {
        topic: Topic::Speed,
        prompt: "A quanti metri al secondo corrispondono 72 km/h?",
        options: ["10 m/s", "36 m/s", "20 m/s"],
        correct: 2,
        explanation: "Per passare da km/h a m/s dividi per 3,6: 72 / 3,6 = 20 m/s.",
    },
    Question {
        topic: Topic::Acceleration,
        prompt: "Un'auto si muove nel verso positivo e passa da 20 m/s a 10 m/s in 5 s. Quanto vale la sua accelerazione media?",
        options: ["−2 m/s²", "+2 m/s²", "+10 m/s²"],
        correct: 0,
        explanation: "a = (10 − 20) / 5 = −2 m/s². Il segno negativo indica che l'accelerazione è opposta al verso positivo; in questo caso l'auto rallenta.",
    },
    Question {
        topic: Topic::Motion,
        prompt: "Per stabilire se un corpo è in movimento, che cosa serve innanzitutto?",
        options: [
            "Conoscere la sua massa",
            "Scegliere un sistema di riferimento",
            "Sapere che la traiettoria è rettilinea",
        ],
        correct: 1,
        explanation: "La posizione e il movimento vanno descritti rispetto a un riferimento: un corpo può essere fermo in un riferimento e in movimento in un altro.",
    },
    Question {
        topic: Topic::UniformRectilinear,
        prompt: "Come appare il grafico spazio-tempo di un moto rettilineo uniforme?",
        options: [
            "Una parabola con pendenza crescente",
            "Una circonferenza",
            "Una retta, la cui pendenza rappresenta la velocità",
        ],
        correct: 2,
        explanation: "Nel MRU la posizione varia linearmente con il tempo. Il grafico spazio-tempo è quindi una retta e la sua pendenza è v.",
    },
    Question {
        topic: Topic::UniformlyAccelerated,
        prompt: "Un corpo parte da fermo e da s₀ = 0 con a = 2 m/s². Quanto spazio percorre in 5 s?",
        options: ["25 m", "10 m", "50 m"],
        correct: 0,
        explanation: "Con v₀ = 0 e s₀ = 0 uso s = ½ · a · t² = ½ · 2 · 5² = 25 m.",
    },
    Question {
        topic: Topic::Circular,
        prompt: "Un punto percorre con moto circolare uniforme una circonferenza di raggio 2 m in un periodo di 4 s. Qual è la sua velocità?",
        options: ["2π m/s", "π m/s (circa 3,14 m/s)", "8 m/s"],
        correct: 1,
        explanation: "v = 2πr / T = (2π · 2) / 4 = π m/s, cioè circa 3,14 m/s.",
    },
];

pub fn question_indices(topic: Option<Topic>) -> Vec<usize> {
    QUESTIONS
        .iter()
        .enumerate()
        .filter(|(_, question)| topic.is_none_or(|topic| question.topic == topic))
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn question_bank_contains_three_questions_per_topic() {
        for topic in Topic::ALL {
            assert_eq!(question_indices(Some(topic)).len(), 3, "{topic:?}");
        }
        assert_eq!(question_indices(None).len(), 18);
    }

    #[test]
    fn every_correct_answer_is_a_valid_option() {
        for question in QUESTIONS {
            assert!(
                question.correct < question.options.len(),
                "{}",
                question.prompt
            );
        }
    }

    #[test]
    fn questions_and_options_are_not_empty() {
        for question in QUESTIONS {
            assert!(!question.prompt.trim().is_empty());
            assert!(!question.explanation.trim().is_empty());
            assert!(
                question
                    .options
                    .iter()
                    .all(|option| !option.trim().is_empty())
            );
        }
    }

    #[test]
    fn question_prompts_are_unique() {
        let prompts: HashSet<_> = QUESTIONS.iter().map(|question| question.prompt).collect();
        assert_eq!(prompts.len(), QUESTIONS.len());
    }
}
