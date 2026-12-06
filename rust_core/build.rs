use std::env;
use std::fs::File;
use std::io::Write;
use std::path::Path;

const MASTER_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

fn mix64(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn encrypt_bytes(input: &[u8], salt: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len());
    let mut state = mix64(MASTER_SEED ^ salt ^ ((input.len() as u64).wrapping_mul(0x517C_C1B7)));
    for (idx, &b) in input.iter().enumerate() {
        state = mix64(state.wrapping_add((idx as u64).wrapping_mul(0x9E37_79B9) ^ 0xA5A5_5A5A));
        let k = (state & 0xFF) as u8;
        let rot = ((state >> 8) & 7) as u32;
        let obf = b.wrapping_add(((idx as u8).wrapping_mul(17)) ^ k).rotate_left(rot) ^ ((state >> 16) as u8);
        out.push(obf);
    }
    out
}

fn write_blob(out: &mut File, name: &str, salt: u64, data: &[u8]) {
    let enc = encrypt_bytes(data, salt);
    write!(out, "pub const {name}_SALT: u64 = 0x{salt:016X};\n").unwrap();
    write!(out, "pub const {name}_BYTES: &[u8] = &[").unwrap();
    for (i, b) in enc.iter().enumerate() {
        if i > 0 {
            write!(out, ",").unwrap();
        }
        write!(out, "{b}").unwrap();
    }
    write!(out, "];\n").unwrap();
}

struct LocEntry {
    id: u32,
    en: &'static str,
    es: &'static str,
    fr: &'static str,
    pt: &'static str,
}

fn localized_entries() -> Vec<LocEntry> {
    vec![
        // App & General (0..19)
        LocEntry {
            id: 0,
            en: "Road of Feathers",
            es: "Road of Feathers",
            fr: "Road of Feathers",
            pt: "Road of Feathers",
        },
        LocEntry {
            id: 1,
            en: "Adults 18+ Tactical Barn Puzzle",
            es: "Puzle Táctico del Granero 18+",
            fr: "Casse-tête Tactique de la Grange 18+",
            pt: "Quebra-cabeça Tático do Celeiro 18+",
        },
        LocEntry {
            id: 2,
            en: "Verifying integrity & cellar seals...",
            es: "Verificando integridad y sellos de la bodega...",
            fr: "Vérification de l'intégrité et des sceaux de la cave...",
            pt: "Verificando integridade e selos da adega...",
        },
        LocEntry {
            id: 3,
            en: "PLAY",
            es: "JUGAR",
            fr: "JOUER",
            pt: "JOGAR",
        },
        LocEntry {
            id: 4,
            en: "LEVELS",
            es: "NIVELES",
            fr: "NIVEAUX",
            pt: "NÍVEIS",
        },
        LocEntry {
            id: 5,
            en: "TAVERN CELLAR",
            es: "BODEGA TABERNA",
            fr: "CAVE TAVERNE",
            pt: "ADEGA TABERNA",
        },
        LocEntry {
            id: 6,
            en: "DAILY TRAIL",
            es: "RUTA DIARIA",
            fr: "PISTE DU JOUR",
            pt: "TRILHA DIÁRIA",
        },
        LocEntry {
            id: 7,
            en: "ALMANAC",
            es: "ALMANAQUE",
            fr: "ALMANACH",
            pt: "ALMANAQUE",
        },
        LocEntry {
            id: 8,
            en: "SETTINGS",
            es: "AJUSTES",
            fr: "PARAMÈTRES",
            pt: "AJUSTES",
        },
        LocEntry {
            id: 9,
            en: "BACK",
            es: "ATRÁS",
            fr: "RETOUR",
            pt: "VOLTAR",
        },
        LocEntry {
            id: 10,
            en: "PAUSE",
            es: "PAUSA",
            fr: "PAUSE",
            pt: "PAUSA",
        },
        LocEntry {
            id: 11,
            en: "RESUME",
            es: "REANUDAR",
            fr: "REPRENDRE",
            pt: "RETOMAR",
        },
        LocEntry {
            id: 12,
            en: "RESTART",
            es: "REINICIAR",
            fr: "RECOMMENCER",
            pt: "REINICIAR",
        },
        LocEntry {
            id: 13,
            en: "NEXT LEVEL",
            es: "SIGUIENTE NIVEL",
            fr: "NIVEAU SUIVANT",
            pt: "PRÓXIMO NÍVEL",
        },
        LocEntry {
            id: 14,
            en: "MENU",
            es: "MENÚ",
            fr: "MENU",
            pt: "MENU",
        },
        LocEntry {
            id: 15,
            en: "GO!",
            es: "¡VAMOS!",
            fr: "PARTIR !",
            pt: "IR!",
        },
        LocEntry {
            id: 16,
            en: "UNDO",
            es: "DESHACER",
            fr: "ANNULER",
            pt: "DESFAZER",
        },
        LocEntry {
            id: 17,
            en: "HINT",
            es: "PISTA",
            fr: "INDICE",
            pt: "DICA",
        },
        LocEntry {
            id: 18,
            en: "CLEAR",
            es: "LIMPIAR",
            fr: "EFFACER",
            pt: "LIMPAR",
        },
        LocEntry {
            id: 19,
            en: "18+ MATURE",
            es: "18+ ADULTOS",
            fr: "18+ ADULTES",
            pt: "18+ ADULTOS",
        },

        // Age Gate 18+ (20..29)
        LocEntry {
            id: 20,
            en: "AGE VERIFICATION — 18+ ONLY",
            es: "VERIFICACIÓN DE EDAD — SOLO 18+",
            fr: "VÉRIFICATION D'ÂGE — 18+ UNIQUEMENT",
            pt: "VERIFICAÇÃO DE IDADE — APENAS 18+",
        },
        LocEntry {
            id: 21,
            en: "Road of Feathers features frequent mature tavern themes, including references to craft whiskey, moonshine, cider, cigars, and pipe tobacco. No real-money wagering is present. You must be at least 18 years old to enter the Old Barn Tavern.",
            es: "Road of Feathers incluye frecuentes temas adultos de taberna, con referencias a whisky artesanal, aguardiente, sidra, puros y tabaco de pipa. No hay apuestas con dinero real. Debes tener al menos 18 años para entrar.",
            fr: "Road of Feathers contient de fréquents thèmes adultes de taverne, incluant des références au whisky artisanal, à l'eau-de-vie, au cidre, aux cigares et au tabac à pipe. Aucun jeu d'argent réel. Vous devez avoir au moins 18 ans.",
            pt: "Road of Feathers contém temas adultos frequentes de taberna, incluindo referências a uísque artesanal, aguardente, cidra, charutos e tabaco de cachimbo. Sem apostas em dinheiro real. Você deve ter 18 anos ou mais.",
        },
        LocEntry {
            id: 22,
            en: "Select your birth year",
            es: "Selecciona tu año de nacimiento",
            fr: "Sélectionnez votre année de naissance",
            pt: "Selecione seu ano de nascimento",
        },
        LocEntry {
            id: 23,
            en: "CONFIRM I AM 18+",
            es: "CONFIRMO QUE TENGO 18+",
            fr: "JE CONFIRME AVOIR 18+",
            pt: "CONFIRMO TER 18+",
        },
        LocEntry {
            id: 24,
            en: "Access Denied (Under 18)",
            es: "Acceso Denegado (Menor de 18)",
            fr: "Accès Refusé (Moins de 18 ans)",
            pt: "Acesso Negado (Menor de 18)",
        },
        LocEntry {
            id: 25,
            en: "This game contains frequent alcohol and tobacco references intended strictly for adults aged 18 and older.",
            es: "Este juego contiene referencias frecuentes a alcohol y tabaco destinadas estrictamente a mayores de 18 años.",
            fr: "Ce jeu contient des références fréquentes à l'alcool et au tabac destinées strictement aux adultes de 18 ans et plus.",
            pt: "Este jogo contém referências frequentes a álcool e tabaco destinadas estritamente a adultos com 18 anos ou mais.",
        },
        LocEntry {
            id: 26,
            en: "BIRTH YEAR",
            es: "AÑO DE NACIMIENTO",
            fr: "ANNÉE DE NAISSANCE",
            pt: "ANO DE NASCIMENTO",
        },

        // Notifications Prompt (30..36)
        LocEntry {
            id: 30,
            en: "DAILY TRAIL REMINDERS",
            es: "AVISOS DE RUTA DIARIA",
            fr: "RAPPELS DE PISTE DU JOUR",
            pt: "LEMBRETES DA TRILHA DIÁRIA",
        },
        LocEntry {
            id: 31,
            en: "Get notified when a fresh 5x5 Daily Barrel Trail drops and when your Tavern Cellar unlocks a new vintage cigar or aged whiskey.",
            es: "Recibe avisos cuando llegue una nueva Ruta Diaria 5x5 y cuando tu Bodega desbloquee un nuevo puro añejo o whisky artesanal.",
            fr: "Recevez une alerte à chaque nouvelle Piste du Jour 5x5 et lorsque votre Cave débloque un nouveau cigare ou whisky vieilli.",
            pt: "Receba avisos quando surgir uma nova Trilha Diária 5x5 e quando sua Adega liberar um novo charuto ou uísque envelhecido.",
        },
        LocEntry {
            id: 32,
            en: "ALLOW NOTIFICATIONS",
            es: "PERMITIR NOTIFICACIONES",
            fr: "AUTORISER LES NOTIFICATIONS",
            pt: "PERMITIR NOTIFICAÇÕES",
        },
        LocEntry {
            id: 33,
            en: "NOT NOW",
            es: "AHORA NO",
            fr: "PLUS TARD",
            pt: "AGORA NÃO",
        },

        // HUD & Gameplay (40..79)
        LocEntry {
            id: 40,
            en: "Level",
            es: "Nivel",
            fr: "Niveau",
            pt: "Nível",
        },
        LocEntry {
            id: 41,
            en: "Steps",
            es: "Pasos",
            fr: "Pas",
            pt: "Passos",
        },
        LocEntry {
            id: 42,
            en: "Shields",
            es: "Escudos",
            fr: "Boucliers",
            pt: "Escudos",
        },
        LocEntry {
            id: 43,
            en: "Turns",
            es: "Giros",
            fr: "Virages",
            pt: "Curvas",
        },
        LocEntry {
            id: 44,
            en: "Par",
            es: "Par",
            fr: "Par",
            pt: "Par",
        },
        LocEntry {
            id: 45,
            en: "Ordered Feathers",
            es: "Plumas en Orden",
            fr: "Plumes Ordonnées",
            pt: "Penas em Ordem",
        },
        LocEntry {
            id: 46,
            en: "Drag or tap adjacent tiles to plot your route, then press GO!",
            es: "Arrastra o toca casillas vecinas para trazar tu ruta y pulsa ¡VAMOS!",
            fr: "Glissez ou touchez les cases voisines pour tracer la route, puis PARTIR !",
            pt: "Arraste ou toque nas casas vizinhas para traçar a rota e aperte IR!",
        },
        LocEntry {
            id: 47,
            en: "ROUTE COMPLETE!",
            es: "¡RUTA COMPLETADA!",
            fr: "ROUTE TERMINÉE !",
            pt: "ROTA CONCLUÍDA!",
        },
        LocEntry {
            id: 48,
            en: "ROUTE FAILED",
            es: "RUTA FALLIDA",
            fr: "ROUTE ÉCHOUÉE",
            pt: "ROTA FALHOU",
        },
        LocEntry {
            id: 49,
            en: "Score",
            es: "Puntos",
            fr: "Score",
            pt: "Pontos",
        },
        LocEntry {
            id: 50,
            en: "Feathers",
            es: "Plumas",
            fr: "Plumes",
            pt: "Penas",
        },
        LocEntry {
            id: 51,
            en: "Stars",
            es: "Estrellas",
            fr: "Étoiles",
            pt: "Estrelas",
        },
        LocEntry {
            id: 52,
            en: "Streak",
            es: "Racha",
            fr: "Série",
            pt: "Sequência",
        },
        LocEntry {
            id: 53,
            en: "PAUSED",
            es: "EN PAUSA",
            fr: "EN PAUSE",
            pt: "PAUSADO",
        },
        LocEntry {
            id: 54,
            en: "New Cellar Reserve Unlocked!",
            es: "¡Nueva Reserva de Bodega Desbloqueada!",
            fr: "Nouvelle Réserve de Cave Débloquée !",
            pt: "Nova Reserva da Adega Desbloqueada!",
        },
        LocEntry {
            id: 55,
            en: "TRY AGAIN",
            es: "REINTENTAR",
            fr: "RÉESSAYER",
            pt: "TENTAR DE NOVO",
        },
        // Validation / Failure reasons (56..65)
        LocEntry {
            id: 56,
            en: "Route did not reach the Finish Coop.",
            es: "La ruta no llegó al Gallinero final.",
            fr: "La route n'a pas atteint le Poulailler final.",
            pt: "A rota não chegou ao Galinheiro final.",
        },
        LocEntry {
            id: 57,
            en: "Collect all feathers before finishing!",
            es: "¡Recoge todas las plumas antes de terminar!",
            fr: "Collectez toutes les plumes avant de finir !",
            pt: "Colete todas as penas antes de terminar!",
        },
        LocEntry {
            id: 58,
            en: "Out of steps! Plot a tighter route.",
            es: "¡Sin pasos! Traza una ruta más corta.",
            fr: "Plus de pas ! Tracez une route plus courte.",
            pt: "Sem passos! Trace uma rota mais curta.",
        },
        LocEntry {
            id: 59,
            en: "Blocked by thorns! Visit a Sunflower first for a Shield.",
            es: "¡Bloqueado por espinas! Pasa por un Girasol para obtener Escudo.",
            fr: "Bloqué par les épines ! Passez sur un Tournesol pour un Bouclier.",
            pt: "Bloqueado por espinhos! Passe num Girassol para ganhar Escudo.",
        },
        LocEntry {
            id: 60,
            en: "Timber Logs allow straight crossing only — no turning on logs!",
            es: "Los Troncos solo permiten cruzar en línea recta, ¡sin girar!",
            fr: "Les Rondins imposent un passage tout droit — interdit de tourner !",
            pt: "Os Troncos permitem apenas cruzar reto — proibido virar!",
        },
        LocEntry {
            id: 61,
            en: "Wrong feather order! Follow numbers 1 → 2 → 3.",
            es: "¡Orden de plumas incorrecto! Sigue 1 → 2 → 3.",
            fr: "Mauvais ordre des plumes ! Suivez 1 → 2 → 3.",
            pt: "Ordem errada das penas! Siga 1 → 2 → 3.",
        },
        LocEntry {
            id: 62,
            en: "Too many turns! Stay within the turn limit.",
            es: "¡Demasiados giros! Respeta el límite de giros.",
            fr: "Trop de virages ! Respectez la limite de virages.",
            pt: "Curvas demais! Respeite o limite de curvas.",
        },
        LocEntry {
            id: 63,
            en: "Blocked by stone or visited tile.",
            es: "Bloqueado por piedra o casilla ya visitada.",
            fr: "Bloqué par une pierre ou une case déjà visitée.",
            pt: "Bloqueado por pedra ou casa já visitada.",
        },
        LocEntry {
            id: 64,
            en: "Security check failed: route integrity mismatch.",
            es: "Error de seguridad: integridad de ruta inválida.",
            fr: "Échec de sécurité : intégrité du trajet invalide.",
            pt: "Falha de segurança: integridade da rota inválida.",
        },
        LocEntry {
            id: 65,
            en: "Hint highlighted the next optimal tile!",
            es: "¡La pista marcó la siguiente casilla óptima!",
            fr: "L'indice a marqué la prochaine case optimale !",
            pt: "A dica destacou a próxima casa ideal!",
        },
        LocEntry {
            id: 66,
            en: "Your current branch is a dead end — undo or clear!",
            es: "Tu ruta actual es un callejón sin salida — ¡deshaz o limpia!",
            fr: "Votre branche actuelle est une impasse — annulez ou effacez !",
            pt: "Seu caminho atual não tem saída — desfaça ou limpe!",
        },

        // Chapters (70..77)
        LocEntry {
            id: 70,
            en: "Chapter I: Cider Yard",
            es: "Capítulo I: Patio de Sidra",
            fr: "Chapitre I : Cour du Cidre",
            pt: "Capítulo I: Pátio da Cidra",
        },
        LocEntry {
            id: 71,
            en: "Hard cider barrels, crisp mornings, and tight step budgets.",
            es: "Barriles de sidra fuerte, mañanas frías y pocos pasos.",
            fr: "Tonneaux de cidre fort, matins frais et budget de pas serré.",
            pt: "Barris de cidra forte, manhãs frias e limite rígido de passos.",
        },
        LocEntry {
            id: 72,
            en: "Chapter II: Bramble & Bourbon",
            es: "Capítulo II: Zarzas y Bourbon",
            fr: "Chapitre II : Ronces et Bourbon",
            pt: "Capítulo II: Espinhos e Bourbon",
        },
        LocEntry {
            id: 73,
            en: "Grab Sunflower Shields to cut through thorn thickets on the bourbon trail.",
            es: "Recoge Escudos de Girasol para atravesar zarzas en la ruta del bourbon.",
            fr: "Prenez les Boucliers Tournesol pour franchir les ronces sur la piste du bourbon.",
            pt: "Pegue Escudos de Girassol para atravessar espinhos na trilha do bourbon.",
        },
        LocEntry {
            id: 74,
            en: "Chapter III: Timber & Tobacco",
            es: "Capítulo III: Troncos y Tabaco",
            fr: "Chapitre III : Rondins et Tabac",
            pt: "Capítulo III: Troncos e Tabaco",
        },
        LocEntry {
            id: 75,
            en: "Cross Timber Logs straight only and gather numbered feathers in cigar-smoke haze.",
            es: "Cruza los Troncos en línea recta y reúne plumas numeradas entre humo de puro.",
            fr: "Traversez les Rondins tout droit et récoltez les plumes numérotées dans la fumée de cigare.",
            pt: "Cruze os Troncos em linha reta e colete penas numeradas na fumaça de charuto.",
        },
        LocEntry {
            id: 76,
            en: "Chapter IV: Midnight Moonshine",
            es: "Capítulo IV: Aguardiente de Medianoche",
            fr: "Chapitre IV : Eau-de-Vie de Minuit",
            pt: "Capítulo IV: Aguardente da Meia-Noite",
        },
        LocEntry {
            id: 77,
            en: "Master-level distillery runs combining shields, straight logs, order, and turn caps.",
            es: "Rutas maestras de destilería combinando escudos, troncos, orden y límite de giros.",
            fr: "Parcours de maître distillateur combinant boucliers, rondins, ordre et limite de virages.",
            pt: "Rotas mestras de destilaria combinando escudos, troncos, ordem e limite de curvas.",
        },

        // Tavern Cellar Screen (80..92)
        LocEntry {
            id: 80,
            en: "OLD BARN TAVERN & HUMIDOR (18+)",
            es: "TABERNA Y HUMIDOR DEL GRANERO (18+)",
            fr: "TAVERNE & CAVE À CIGARES (18+)",
            pt: "TABERNA E UMIDOR DO CELEIRO (18+)",
        },
        LocEntry {
            id: 81,
            en: "Collect stars and feathers to unlock aged farm spirits and hand-rolled cigars. Equip any unlocked bottle or cigar to customize your golden route trail.",
            es: "Reúne estrellas y plumas para desbloquear licores añejos y puros artesanales. Equipa cualquier reserva para personalizar el brillo de tu ruta.",
            fr: "Accumulez étoiles et plumes pour débloquer spiritueux vieillis et cigares roulés main. Équipez une réserve pour personnaliser votre piste.",
            pt: "Acumule estrelas e penas para liberar destilados envelhecidos e charutos artesanais. Equipe qualquer reserva para personalizar sua trilha.",
        },
        LocEntry {
            id: 82,
            en: "SPIRITS & BREWS",
            es: "LICORES Y CERVEZAS",
            fr: "SPIRITUEUX & BIÈRES",
            pt: "DESTILADOS & CERVEJAS",
        },
        LocEntry {
            id: 83,
            en: "CIGARS & PIPE TOBACCO",
            es: "PUROS Y TABACO DE PIPA",
            fr: "CIGARES & TABAC À PIPE",
            pt: "CHARUTOS & TABACO",
        },
        LocEntry {
            id: 84,
            en: "EQUIPPED",
            es: "EQUIPADO",
            fr: "ÉQUIPÉ",
            pt: "EQUIPADO",
        },
        LocEntry {
            id: 85,
            en: "EQUIP TRAIL",
            es: "EQUIPAR RUTA",
            fr: "ÉQUIPER PISTE",
            pt: "EQUIPAR TRILHA",
        },
        LocEntry {
            id: 86,
            en: "LOCKED",
            es: "BLOQUEADO",
            fr: "VERROUILLÉ",
            pt: "BLOQUEADO",
        },
        LocEntry {
            id: 87,
            en: "Requires Stars",
            es: "Requiere Estrellas",
            fr: "Requiert Étoiles",
            pt: "Requer Estrelas",
        },
        LocEntry {
            id: 88,
            en: "Fictional adult theme (18+): alcohol and tobacco references are purely thematic storytelling. Drink responsibly in real life.",
            es: "Tema adulto ficticio (18+): las referencias a alcohol y tabaco son puramente narrativas. Consume con responsabilidad.",
            fr: "Thème adulte fictif (18+) : les références à l'alcool et au tabac sont purement narratives. Consommez avec modération.",
            pt: "Tema adulto fictício (18+): referências a álcool e tabaco são puramente narrativas. Consuma com responsabilidade.",
        },
        LocEntry {
            id: 89,
            en: "Tasting & Smoke Note",
            es: "Nota de Cata y Humo",
            fr: "Note de Dégustation",
            pt: "Nota de Degustação",
        },

        // Daily Trail Screen (93..99)
        LocEntry {
            id: 93,
            en: "DAILY DISTILLERY TRAIL",
            es: "RUTA DIARIA DE DESTILERÍA",
            fr: "PISTE QUOTIDIENNE DE LA DISTILLERIE",
            pt: "TRILHA DIÁRIA DA DESTILARIA",
        },
        LocEntry {
            id: 94,
            en: "A verified 5x5 tactical route generated fresh every day. One clear per day, bonus score for keeping the streak.",
            es: "Una ruta táctica 5x5 verificada, nueva cada día. Una por día, con bono por mantener la racha.",
            fr: "Un parcours tactique 5x5 vérifié, nouveau chaque jour. Un par jour, bonus pour garder la série.",
            pt: "Uma rota tática 5x5 verificada, nova todo dia. Uma por dia, com bônus por manter a sequência.",
        },
        LocEntry {
            id: 95,
            en: "TODAY'S RUN COMPLETED",
            es: "RUTA DE HOY COMPLETADA",
            fr: "COURSE DU JOUR TERMINÉE",
            pt: "TRILHA DE HOJE CONCLUÍDA",
        },
        LocEntry {
            id: 96,
            en: "START DAILY TRAIL",
            es: "INICIAR RUTA DIARIA",
            fr: "LANCER LA PISTE DU JOUR",
            pt: "INICIAR TRILHA DIÁRIA",
        },
        LocEntry {
            id: 97,
            en: "Daily Seed",
            es: "Semilla Diaria",
            fr: "Graine du Jour",
            pt: "Semente Diária",
        },

        // Almanac / Codex & Security (100..119)
        LocEntry {
            id: 100,
            en: "FIELD ALMANAC & INTEGRITY",
            es: "ALMANAQUE E INTEGRIDAD",
            fr: "ALMANACH & INTÉGRITÉ",
            pt: "ALMANAQUE E INTEGRIDADE",
        },
        LocEntry {
            id: 101,
            en: "Stone Boulder",
            es: "Roca Sólida",
            fr: "Rocher Solide",
            pt: "Pedra Sólida",
        },
        LocEntry {
            id: 102,
            en: "Impassable wall. Plan your path around boulders.",
            es: "Muro infranqueable. Planea tu camino rodeando las rocas.",
            fr: "Mur infranchissable. Contournez les rochers.",
            pt: "Parede intransponível. Contorne as pedras.",
        },
        LocEntry {
            id: 103,
            en: "Sunflower Tonic",
            es: "Girasol Tónico",
            fr: "Tournesol Tonique",
            pt: "Girassol Tônico",
        },
        LocEntry {
            id: 104,
            en: "Grants +1 Thorn Shield (lets you step through 1 Bramble) and restores +1 bonus step.",
            es: "Otorga +1 Escudo contra Espinas (cruza 1 Zarza) y recupera +1 paso extra.",
            fr: "Accorde +1 Bouclier Épines (traverse 1 Ronce) et rend +1 pas bonus.",
            pt: "Concede +1 Escudo de Espinhos (cruza 1 Espinheiro) e dá +1 passo bônus.",
        },
        LocEntry {
            id: 105,
            en: "Thorn Bramble",
            es: "Zarza Espinosa",
            fr: "Ronce Épineuse",
            pt: "Espinheiro",
        },
        LocEntry {
            id: 106,
            en: "Hazardous red spikes. Passable ONLY while carrying an active Sunflower Shield.",
            es: "Espinas rojas peligrosas. Transitable SOLO con un Escudo de Girasol activo.",
            fr: "Épines rouges dangereuses. Franchissable UNIQUEMENT avec un Bouclier Tournesol.",
            pt: "Espinhos vermelhos perigosos. Cruzável APENAS com um Escudo de Girassol ativo.",
        },
        LocEntry {
            id: 107,
            en: "Timber Logs",
            es: "Troncos de Madera",
            fr: "Rondins de Bois",
            pt: "Troncos de Madeira",
        },
        LocEntry {
            id: 108,
            en: "Momentum bridge: you MUST exit in the exact same direction you entered. No turns on logs!",
            es: "Puente de inercia: DEBES salir en la misma dirección en que entraste. ¡Sin girar!",
            fr: "Pont d'élan : vous DEVEZ sortir dans la même direction qu'à l'entrée. Aucun virage !",
            pt: "Ponte de impulso: você DEVE sair na mesma direção em que entrou. Sem curvas!",
        },
        LocEntry {
            id: 109,
            en: "Ordered Feathers & Turn Cap",
            es: "Plumas en Orden y Límite de Giros",
            fr: "Plumes Ordonnées & Limite de Virages",
            pt: "Penas Ordenadas e Limite de Curvas",
        },
        LocEntry {
            id: 110,
            en: "Numbered feathers must be picked up 1 → 2 → 3. Chapter IV also limits how many 90° turns your path may contain.",
            es: "Las plumas numeradas deben recogerse 1 → 2 → 3. El Capítulo IV también limita los giros de 90°.",
            fr: "Les plumes numérotées se ramassent dans l'ordre 1 → 2 → 3. Le Chapitre IV limite aussi les virages à 90°.",
            pt: "Penas numeradas devem ser coletadas 1 → 2 → 3. O Capítulo IV também limita curvas de 90°.",
        },
        LocEntry {
            id: 111,
            en: "ANTI-CHEAT STATUS",
            es: "ESTADO ANTI-TRAMPAS",
            fr: "STATUT ANTI-TRICHE",
            pt: "STATUS ANTI-TRAPAÇA",
        },
        LocEntry {
            id: 112,
            en: "VERIFIED & SEALED",
            es: "VERIFICADO Y SELLADO",
            fr: "VÉRIFIÉ ET SCELLÉ",
            pt: "VERIFICADO E SELADO",
        },
        LocEntry {
            id: 113,
            en: "TAMPER DETECTED",
            es: "ALTERACIÓN DETECTADA",
            fr: "ALTÉRATION DÉTECTÉE",
            pt: "ADULTERAÇÃO DETECTADA",
        },
        LocEntry {
            id: 114,
            en: "Levels Cleared",
            es: "Niveles Superados",
            fr: "Niveaux Terminés",
            pt: "Níveis Concluídos",
        },
        LocEntry {
            id: 115,
            en: "Total Score",
            es: "Puntuación Total",
            fr: "Score Total",
            pt: "Pontuação Total",
        },
        LocEntry {
            id: 116,
            en: "Tavern Rank",
            es: "Rango de Taberna",
            fr: "Rang de Taverne",
            pt: "Patente da Taberna",
        },
        LocEntry {
            id: 117,
            en: "Cellar Collection",
            es: "Colección de Bodega",
            fr: "Collection de Cave",
            pt: "Coleção da Adega",
        },

        // Settings & Legal (120..136)
        LocEntry {
            id: 120,
            en: "LANGUAGE",
            es: "IDIOMA",
            fr: "LANGUE",
            pt: "IDIOMA",
        },
        LocEntry {
            id: 121,
            en: "SOUND EFFECTS",
            es: "EFECTOS DE SONIDO",
            fr: "EFFETS SONORES",
            pt: "EFEITOS SONOROS",
        },
        LocEntry {
            id: 122,
            en: "HAPTIC FEEDBACK",
            es: "VIBRACIÓN HÁPTICA",
            fr: "RETOUR HAPTIQUE",
            pt: "RESPOSTA TÁTIL",
        },
        LocEntry {
            id: 123,
            en: "DAILY REMINDERS",
            es: "RECORDATORIOS DIARIOS",
            fr: "RAPPELS QUOTIDIENS",
            pt: "LEMBRETES DIÁRIOS",
        },
        LocEntry {
            id: 124,
            en: "PRIVACY POLICY",
            es: "POLÍTICA DE PRIVACIDAD",
            fr: "POLITIQUE DE CONFIDENTIALITÉ",
            pt: "POLÍTICA DE PRIVACIDADE",
        },
        LocEntry {
            id: 125,
            en: "SUPPORT CENTER",
            es: "CENTRO DE SOPORTE",
            fr: "CENTRE D'AIDE",
            pt: "CENTRAL DE SUPORTE",
        },
        LocEntry {
            id: 126,
            en: "RATE ON APP STORE",
            es: "VALORAR EN APP STORE",
            fr: "NOTER SUR L'APP STORE",
            pt: "AVALIAR NA APP STORE",
        },
        LocEntry {
            id: 127,
            en: "RESET PROGRESS",
            es: "REINICIAR PROGRESO",
            fr: "RÉINITIALISER LA PROGRESSION",
            pt: "REINICIAR PROGRESSO",
        },
        LocEntry {
            id: 128,
            en: "Reset all levels and cellar reserves?",
            es: "¿Reiniciar todos los niveles y reservas de la bodega?",
            fr: "Réinitialiser tous les niveaux et réserves de la cave ?",
            pt: "Reiniciar todos os níveis e reservas da adega?",
        },
        LocEntry {
            id: 129,
            en: "CONFIRM RESET",
            es: "CONFIRMAR REINICIO",
            fr: "CONFIRMER",
            pt: "CONFIRMAR",
        },
        LocEntry {
            id: 130,
            en: "CANCEL",
            es: "CANCELAR",
            fr: "ANNULER",
            pt: "CANCELAR",
        },
        LocEntry {
            id: 131,
            en: "LEGAL & MATURE RATING (18+)",
            es: "LEGAL Y CLASIFICACIÓN 18+",
            fr: "MENTIONS LÉGALES & 18+",
            pt: "LEGAL E CLASSIFICAÇÃO 18+",
        },
        LocEntry {
            id: 132,
            en: "Rated 18+ for frequent alcohol and tobacco references in our fictional farm tavern setting. Strictly zero real-money or simulated gambling.",
            es: "Clasificado 18+ por referencias frecuentes a alcohol y tabaco en nuestra taberna rural ficticia. Cero apuestas reales o simuladas.",
            fr: "Classé 18+ pour ses références fréquentes à l'alcool et au tabac dans notre taverne fictive. Zéro jeu d'argent réel ou simulé.",
            pt: "Classificado 18+ por referências frequentes a álcool e tabaco em nossa taberna rural fictícia. Zero apostas reais ou simuladas.",
        },
        LocEntry {
            id: 133,
            en: "Engine Build & Seal",
            es: "Motor y Sello",
            fr: "Moteur & Sceau",
            pt: "Motor e Selo",
        },

        // Tavern Ranks (140..145)
        LocEntry {
            id: 140,
            en: "Cider Novice",
            es: "Novato de Sidra",
            fr: "Novice du Cidre",
            pt: "Novato da Cidra",
        },
        LocEntry {
            id: 141,
            en: "Barrel Runner",
            es: "Corredor de Barriles",
            fr: "Coureur de Tonneaux",
            pt: "Corredor de Barris",
        },
        LocEntry {
            id: 142,
            en: "Bourbon Scout",
            es: "Explorador del Bourbon",
            fr: "Éclaireur du Bourbon",
            pt: "Batedor do Bourbon",
        },
        LocEntry {
            id: 143,
            en: "Cigar Captain",
            es: "Capitán del Puro",
            fr: "Capitaine du Cigare",
            pt: "Capitão do Charuto",
        },
        LocEntry {
            id: 144,
            en: "Master Distiller",
            es: "Maestro Destilador",
            fr: "Maître Distillateur",
            pt: "Mestre Destilador",
        },
        LocEntry {
            id: 145,
            en: "Grand Legend of the Old Still",
            es: "Gran Leyenda del Alambique",
            fr: "Légende du Vieil Alambic",
            pt: "Lenda do Velho Alambique",
        },

        // Frequent Mature Alcohol & Tobacco Tavern Quotes (150..161)
        LocEntry {
            id: 150,
            en: "“Pour two fingers of smoked rye whiskey and plot clean — no drunken detours!”",
            es: "«Sirve dos dedos de whisky de centeno ahumado y traza limpio, ¡sin rodeos ebrios!»",
            fr: "« Servez deux doigts de whisky de seigle fumé et tracez net — pas de détours ivres ! »",
            pt: "“Sirva dois dedos de uísque de centeio defumado e trace limpo — sem desvios bêbados!”",
        },
        LocEntry {
            id: 151,
            en: "“Light a Virginia pipe and count every tile before the cider cask runs dry.”",
            es: "«Enciende una pipa de tabaco Virginia y cuenta cada casilla antes de que se acabe la sidra.»",
            fr: "« Allumez une pipe de tabac de Virginie et comptez chaque case avant que le cidre ne tarisse. »",
            pt: "“Acenda um cachimbo de tabaco Virgínia e conte cada casa antes que o barril de cidra seque.”",
        },
        LocEntry {
            id: 152,
            en: "“Old Rooster's rule: bourbon warms the wings, sunflowers tame the thorns.”",
            es: "«Regla del Viejo Gallo: el bourbon templa las alas y los girasoles doman las zarzas.»",
            fr: "« Règle du Vieux Coq : le bourbon réchauffe les ailes, le tournesol dompte les ronces. »",
            pt: "“Regra do Velho Galo: o bourbon aquece as asas e os girassóis domam os espinhos.”",
        },
        LocEntry {
            id: 153,
            en: "“Ash your Churchill cigar, hold your nerve, and never turn on slippery timber!”",
            es: "«Sacude la ceniza de tu puro Churchill, mantén el pulso y nunca gires sobre los troncos.»",
            fr: "« Secouez la cendre de votre cigare Churchill, gardez votre sang-froid et ne tournez jamais sur les rondins ! »",
            pt: "“Bata a cinza do seu charuto Churchill, firme a mão e nunca vire sobre os troncos!”",
        },
        LocEntry {
            id: 154,
            en: "“Midnight moonshine burns strong at 110 proof — one sloppy turn spoils the batch.”",
            es: "«El aguardiente de medianoche arde a 55° — un mal giro arruina todo el lote.»",
            fr: "« L'eau-de-vie de minuit brûle à 55° — un seul mauvais virage gâche la cuvée. »",
            pt: "“A aguardente da meia-noite queima forte a 55° — uma curva errada estraga o lote.”",
        },
        LocEntry {
            id: 155,
            en: "“A cold pint of barn stout awaits every rooster who beats Par on the first try.”",
            es: "«Una pinta fría de cerveza negra espera al gallo que iguale el Par al primer intento.»",
            fr: "« Une pinte fraîche de stout de la grange attend tout coq qui bat le Par du premier coup. »",
            pt: "“Uma caneca gelada de stout do celeiro espera quem bater o Par na primeira tentativa.”",
        },
        LocEntry {
            id: 156,
            en: "“Cured dark tobacco leaves smell finest right after clearing a thorny bourbon hedge.”",
            es: "«Las hojas de tabaco oscuro curado huelen mejor tras cruzar un seto de espinas y bourbon.»",
            fr: "« Les feuilles de tabac brun séché sentent encore meilleur après avoir franchi les ronces. »",
            pt: "“Folhas de tabaco escuro curado cheiram melhor depois de vencer os espinhos do bourbon.”",
        },
        LocEntry {
            id: 157,
            en: "“Keep the spiced rum locked in the coop — only sharp minds reach the finish house.”",
            es: "«Guarda el ron especiado bajo llave — solo las mentes agudas llegan al gallinero.»",
            fr: "« Gardez le rhum épicé sous clé — seuls les esprits affûtés atteignent le poulailler. »",
            pt: "“Guarde o rum especiado trancado — só mentes afiadas chegam ao galinheiro.”",
        },

        // 12 Tavern Cellar Items: Names (200..211), Subtitles/ABV/Origin (220..231), Descriptions (240..251)
        // 0: Spirit - Rooster Rye Whiskey
        LocEntry { id: 200, en: "Rooster Rye Whiskey", es: "Whisky de Centeno Gallo", fr: "Whisky de Seigle du Coq", pt: "Uísque de Centeio do Galo" },
        LocEntry { id: 220, en: "Small-Batch Rye • 46% ABV • 8 Yrs", es: "Centeno Artesanal • 46% Vol • 8 Años", fr: "Seigle Artisanal • 46% Vol • 8 Ans", pt: "Centeio Artesanal • 46% Vol • 8 Anos" },
        LocEntry { id: 240, en: "Charred oak barrel whiskey poured at dusk in the red barn tavern. Peppery finish with toasted grain.", es: "Whisky en barrica de roble tostado servido al atardecer en la taberna. Final especiado con grano tostado.", fr: "Whisky en fût de chêne brûlé servi au crépuscule à la taverne. Finale poivrée aux céréales grillées.", pt: "Uísque em barril de carvalho tostado servido ao entardecer na taberna. Final picante de grão torrado." },

        // 1: Spirit - Smoked Orchard Hard Cider
        LocEntry { id: 201, en: "Smoked Orchard Hard Cider", es: "Sidra Fuerte Ahumada", fr: "Cidre Fort Fumé du Verger", pt: "Cidra Forte Defumada" },
        LocEntry { id: 221, en: "Barrel-Aged Cider • 7.8% ABV • Oak Cask", es: "Sidra en Barrica • 7,8% Vol • Roble", fr: "Cidre en Fût • 7,8% Vol • Chêne", pt: "Cidra em Barril • 7,8% Vol • Carvalho" },
        LocEntry { id: 241, en: "Dry fermented heirloom apples rested in used bourbon staves. Crisp, tart, and strictly for grown patrons.", es: "Manzanas fermentadas en seco y reposadas en duelas de bourbon. Seca, ácida y solo para adultos.", fr: "Pommes anciennes fermentées à sec en fûts de bourbon. Sec, vif et strictement réservé aux adultes.", pt: "Maçãs fermentadas secas descansadas em barris de bourbon. Seca, ácida e exclusiva para adultos." },

        // 2: Spirit - Copper Still Bourbon
        LocEntry { id: 202, en: "Copper Still Bourbon", es: "Bourbon de Alambique de Cobre", fr: "Bourbon d'Alambic en Cuivre", pt: "Bourbon de Alambique de Cobre" },
        LocEntry { id: 222, en: "Single Barrel • 51% ABV • Kentucky Mash", es: "Barrica Única • 51% Vol • Maíz", fr: "Fût Unique • 51% Vol • Maïs", pt: "Barril Único • 51% Vol • Milho" },
        LocEntry { id: 242, en: "Warm caramel, charred hickory, and vanilla smoke distilled behind the windmill after harvest.", es: "Caramelo cálido, nogal tostado y humo de vainilla destilado tras el molino después de la cosecha.", fr: "Caramel chaud, hickory brûlé et fumée de vanille distillés derrière le moulin après la récolte.", pt: "Caramelo quente, nogueira tostada e fumaça de baunilha destilados atrás do moinho após a colheita." },

        // 3: Spirit - Peat & Feather Dark Stout
        LocEntry { id: 203, en: "Peat & Feather Imperial Stout", es: "Stout Imperial Turba y Pluma", fr: "Stout Impériale Tourbe & Plume", pt: "Stout Imperial Turfa e Pena" },
        LocEntry { id: 223, en: "Imperial Ale • 10.5% ABV • Whiskey Cask", es: "Cerveza Imperial • 10,5% Vol • Barrica", fr: "Bière Impériale • 10,5% Vol • Fût", pt: "Cerveja Imperial • 10,5% Vol • Barril" },
        LocEntry { id: 243, en: "Pitch-black roasted malt ale aged in peated whiskey barrels with dark espresso foam.", es: "Cerveza negra de malta tostada envejecida en barricas de whisky ahumado con espuma de espresso.", fr: "Bière noire au malt torréfié vieillie en fûts de whisky tourbé avec mousse d'espresso.", pt: "Cerveja escura de malte torrado envelhecida em barris de uísque turfado com espuma de café." },

        // 4: Spirit - Spiced Barn Rum
        LocEntry { id: 204, en: "Spiced Barn Black Rum", es: "Ron Negro Especiado del Granero", fr: "Rhum Noir Épicé de la Grange", pt: "Rum Negro Especiado do Celeiro" },
        LocEntry { id: 224, en: "Dark Molasses Rum • 48% ABV • 12 Yrs", es: "Ron de Melaza • 48% Vol • 12 Años", fr: "Rhum Mélasse • 48% Vol • 12 Ans", pt: "Rum de Melaço • 48% Vol • 12 Anos" },
        LocEntry { id: 244, en: "Clove, burnt molasses, and nutmeg spirit kept under lock for veterans of the timber trails.", es: "Clavo, melaza quemada y nuez moscada guardados bajo llave para veteranos de las rutas de troncos.", fr: "Clou de girofle, mélasse brûlée et muscade gardés sous clé pour les vétérans des rondins.", pt: "Cravo, melaço queimado e noz-moscada guardados a sete chaves para veteranos dos troncos." },

        // 5: Spirit - Midnight Barn Moonshine
        LocEntry { id: 205, en: "Midnight Barn Moonshine", es: "Aguardiente de Medianoche", fr: "Eau-de-Vie de Minuit", pt: "Aguardente da Meia-Noite" },
        LocEntry { id: 225, en: "Unaged Corn Spirit • 55% ABV • 110 Proof", es: "Destilado de Maíz • 55% Vol • 110 Proof", fr: "Alcool de Maïs • 55% Vol • 110 Proof", pt: "Destilado de Milho • 55% Vol • 110 Proof" },
        LocEntry { id: 245, en: "Crystal-clear mason jar spirit distilled under moonlight. Reserved strictly for Chapter IV masters.", es: "Destilado cristalino en frasco de vidrio hecho bajo la luna. Reservado a maestros del Capítulo IV.", fr: "Alcool cristallin en bocal distillé au clair de lune. Réservé aux maîtres du Chapitre IV.", pt: "Destilado cristalino em pote de vidro feito sob o luar. Reservado aos mestres do Capítulo IV." },

        // 6: Tobacco - Hayloft Churchill Cigar
        LocEntry { id: 206, en: "Hayloft Churchill Cigar", es: "Puro Churchill del Pajar", fr: "Cigare Churchill du Fenil", pt: "Charuto Churchill do Palheiro" },
        LocEntry { id: 226, en: "Hand-Rolled Maduro • Full Body • 7 in", es: "Maduro a Mano • Cuerpo Alto • 18 cm", fr: "Maduro Roulé Main • Corsé • 18 cm", pt: "Maduro Artesanal • Encorpado • 18 cm" },
        LocEntry { id: 246, en: "Dark fermented wrapper with cedar, roasted cocoa, and heavy barnyard smoke notes.", es: "Capa oscura fermentada con notas de cedro, cacao tostado y denso humo de madera.", fr: "Cape sombre fermentée aux notes de cèdre, cacao torréfié et fumée boisée.", pt: "Capa escura fermentada com notas de cedro, cacau torrado e fumaça amadeirada." },

        // 7: Tobacco - Briar Coop Smoking Pipe
        LocEntry { id: 207, en: "Briar Coop Smoking Pipe", es: "Pipa de Brezo del Gallinero", fr: "Pipe en Bruyère du Poulailler", pt: "Cachimbo de Urze do Galinheiro" },
        LocEntry { id: 227, en: "Carved Briar • Latakia Blend • Aged", es: "Brezo Tallado • Mezcla Latakia", fr: "Bruyère Sculptée • Mélange Latakia", pt: "Urze Entalhada • Mistura Latakia" },
        LocEntry { id: 247, en: "Smoky fire-cured tobacco packed in seasoned briar wood — the Old Tavern Keeper's evening ritual.", es: "Tabaco curado al fuego en brezo curado: el ritual nocturno del viejo tabernero.", fr: "Tabac séché au feu dans une bruyère culottée — le rituel du soir du vieux tavernier.", pt: "Tabaco curado no fogo em cachimbo de urze — o ritual noturno do velho taverneiro." },

        // 8: Tobacco - Cured Virginia Gold Leaf
        LocEntry { id: 208, en: "Cured Virginia Gold Leaf", es: "Hoja Dorada de Virginia Curada", fr: "Feuille d'Or de Virginie Séchée", pt: "Folha Dourada Virgínia Curada" },
        LocEntry { id: 228, en: "Flue-Cured Tobacco • Medium • Sun-Dried", es: "Tabaco Curado • Medio • Secado al Sol", fr: "Tabac Séché • Moyen • Soleil", pt: "Tabaco Curado • Médio • Seco ao Sol" },
        LocEntry { id: 248, en: "Golden barn-hung tobacco leaves cured over slow hickory embers for sweet hay and spice aroma.", es: "Hojas doradas colgadas en el granero y curadas sobre brasas lentas de nogal.", fr: "Feuilles dorées suspendues dans la grange et séchées sur braises de hickory.", pt: "Folhas douradas penduradas no celeiro e curadas em brasas lentas de nogueira." },

        // 9: Tobacco - Smokehouse Toro Maduro
        LocEntry { id: 209, en: "Smokehouse Toro Maduro", es: "Toro Maduro del Ahumadero", fr: "Toro Maduro du Fumoir", pt: "Toro Maduro do Defumador" },
        LocEntry { id: 229, en: "Double Ligero Cigar • Strong • Cedar Box", es: "Puro Doble Ligero • Fuerte • Cedro", fr: "Cigare Double Ligero • Fort • Cèdre", pt: "Charuto Duplo Ligero • Forte • Cedro" },
        LocEntry { id: 249, en: "Slow-burning thick cigar aged in charred bourbon wood boxes. Earthy espresso and black pepper.", es: "Puro grueso de quemado lento añejado en cajas de madera de bourbon. Espresso y pimienta negra.", fr: "Cigare épais à combustion lente vieilli en coffrets de bois de bourbon. Espresso et poivre noir.", pt: "Charuto encorpado de queima lenta envelhecido em caixas de carvalho de bourbon." },

        // 10: Tobacco - Amber Ash Cigarillos
        LocEntry { id: 210, en: "Amber Ash Cigarillos", es: "Puritos Ceniza Ámbar", fr: "Cigarillos Cendre Ambrée", pt: "Cigarrilhas Cinza Âmbar" },
        LocEntry { id: 230, en: "Tin of 10 • Dry-Cured Sumatra Wrapper", es: "Lata de 10 • Capa Sumatra Seca", fr: "Boîte de 10 • Cape Sumatra Sèche", pt: "Lata com 10 • Capa Sumatra Seca" },
        LocEntry { id: 250, en: "Short aromatic smokes paired with dry hard cider between fierce 5x5 route puzzles.", es: "Caladas cortas aromáticas que acompañan la sidra seca entre puzles tácticos 5x5.", fr: "Bouffées courtes aromatiques accompagnant le cidre sec entre deux casse-têtes 5x5.", pt: "Tragadas curtas aromáticas que acompanham a cidra seca entre desafios táticos 5x5." },

        // 11: Tobacco - Old Farmer's Reserve Blend
        LocEntry { id: 211, en: "Old Farmer's Reserve Blend", es: "Mezcla Reserva del Viejo Granjero", fr: "Mélange Réserve du Vieux Fermier", pt: "Mistura Reserva do Velho Fazendeiro" },
        LocEntry { id: 231, en: "Whiskey-Infused Pipe Flake • Vintage", es: "Tabaco en Escamas al Whisky • Añejo", fr: "Flake au Whisky • Millésime", pt: "Tabaco em Flocos ao Uísque • Safra" },
        LocEntry { id: 251, en: "Pressed dark pipe tobacco lightly misted with 12-year rye whiskey. The crown jewel of the humidor.", es: "Tabaco de pipa prensado rociado con whisky de centeno de 12 años. La joya del humidor.", fr: "Tabac à pipe pressé brumisé au whisky de seigle 12 ans. Le joyau de la cave à cigares.", pt: "Tabaco de cachimbo prensado umedecido com uísque de centeio 12 anos. A joia do umidor." },

        // Trail theme names (260..265)
        LocEntry { id: 260, en: "Golden Feather Glow", es: "Brillo Pluma Dorada", fr: "Lueur Plume Dorée", pt: "Brilho Pena Dourada" },
        LocEntry { id: 261, en: "Amber Rye Flame", es: "Llama Centeno Ámbar", fr: "Flamme Seigle Ambré", pt: "Chama Centeio Âmbar" },
        LocEntry { id: 262, en: "Bourbon Copper", es: "Cobre Bourbon", fr: "Cuivre Bourbon", pt: "Cobre Bourbon" },
        LocEntry { id: 263, en: "Cigar Ember Crimson", es: "Brasa de Puro Carmesí", fr: "Braise Cigare Carmin", pt: "Brasa de Charuto Carmesim" },
        LocEntry { id: 264, en: "Moonshine Silver Frost", es: "Escarcha Aguardiente", fr: "Givre Eau-de-Vie", pt: "Prata Aguardente" },
        LocEntry { id: 265, en: "Emerald Orchard Mist", es: "Niebla Esmeralda", fr: "Brume Émeraude", pt: "Névoa Esmeralda" },

        // Language names & extra UI (300..)
        LocEntry { id: 300, en: "English", es: "English", fr: "English", pt: "English" },
        LocEntry { id: 301, en: "Español", es: "Español", fr: "Español", pt: "Español" },
        LocEntry { id: 302, en: "Français", es: "Français", fr: "Français", pt: "Français" },
        LocEntry { id: 303, en: "Português", es: "Português", fr: "Português", pt: "Português" },
        LocEntry { id: 304, en: "Hints", es: "Pistas", fr: "Indices", pt: "Dicas" },
        LocEntry { id: 305, en: "Best", es: "Mejor", fr: "Record", pt: "Recorde" },
        LocEntry { id: 306, en: "Daily Streak", es: "Racha Diaria", fr: "Série Quotidienne", pt: "Sequência Diária" },
        LocEntry { id: 307, en: "Daily Bonus", es: "Bono Diario", fr: "Bonus du Jour", pt: "Bônus Diário" },
        LocEntry { id: 308, en: "Clear the previous level to unlock.", es: "Supera el nivel anterior para desbloquear.", fr: "Terminez le niveau précédent pour débloquer.", pt: "Conclua o nível anterior para desbloquear." },
        LocEntry { id: 309, en: "Chapter", es: "Capítulo", fr: "Chapitre", pt: "Capítulo" },
        LocEntry { id: 310, en: "Perfect route! Par matched.", es: "¡Ruta perfecta! Par igualado.", fr: "Route parfaite ! Par atteint.", pt: "Rota perfeita! Par alcançado." },
        LocEntry { id: 312, en: "Timing anomaly detected — route rejected.", es: "Anomalía de tiempo detectada: ruta rechazada.", fr: "Anomalie de timing détectée — route rejetée.", pt: "Anomalia de tempo detectada — rota rejeitada." },
        LocEntry { id: 313, en: "Steps left", es: "Pasos restantes", fr: "Pas restants", pt: "Passos restantes" },
        LocEntry { id: 315, en: "OK", es: "OK", fr: "OK", pt: "OK" },
        LocEntry { id: 316, en: "Device Integrity", es: "Integridad del Dispositivo", fr: "Intégrité de l'Appareil", pt: "Integridade do Dispositivo" },
        LocEntry { id: 317, en: "Save Integrity", es: "Integridad del Guardado", fr: "Intégrité de la Sauvegarde", pt: "Integridade do Salvamento" },
        LocEntry { id: 318, en: "Session Integrity", es: "Integridad de la Sesión", fr: "Intégrité de la Session", pt: "Integridade da Sessão" },
        LocEntry { id: 320, en: "Finish Coop", es: "Gallinero Final", fr: "Poulailler Final", pt: "Galinheiro Final" },
        LocEntry { id: 321, en: "The final tile. You may only enter it once every feather is collected.", es: "La casilla final. Solo puedes entrar con todas las plumas recogidas.", fr: "La case finale. Accessible uniquement avec toutes les plumes.", pt: "A casa final. Só pode entrar com todas as penas coletadas." },
        LocEntry { id: 322, en: "Feather", es: "Pluma", fr: "Plume", pt: "Pena" },
        LocEntry { id: 323, en: "Collect every feather. Each tile can be visited only once — the route may never cross itself.", es: "Recoge todas las plumas. Cada casilla se visita una sola vez: la ruta nunca se cruza.", fr: "Ramassez toutes les plumes. Chaque case ne se visite qu'une fois — la route ne se croise jamais.", pt: "Colete todas as penas. Cada casa só pode ser visitada uma vez — a rota nunca se cruza." },
        LocEntry { id: 325, en: "Come back tomorrow for a fresh trail.", es: "Vuelve mañana para una nueva ruta.", fr: "Revenez demain pour une nouvelle piste.", pt: "Volte amanhã para uma nova trilha." },
        LocEntry { id: 326, en: "A fresh Daily Distillery Trail is waiting in the barn.", es: "Una nueva Ruta Diaria de Destilería te espera en el granero.", fr: "Une nouvelle Piste de la Distillerie vous attend à la grange.", pt: "Uma nova Trilha Diária da Destilaria espera no celeiro." },
        LocEntry { id: 328, en: "Tiles must be adjacent to the end of your route.", es: "Las casillas deben ser vecinas al final de tu ruta.", fr: "Les cases doivent toucher la fin de votre route.", pt: "As casas devem ser vizinhas ao fim da rota." },
        LocEntry { id: 329, en: "No hints left for this level.", es: "No quedan pistas para este nivel.", fr: "Plus d'indices pour ce niveau.", pt: "Sem dicas restantes neste nível." },
        LocEntry { id: 330, en: "HOW TO PLAY", es: "CÓMO JUGAR", fr: "COMMENT JOUER", pt: "COMO JOGAR" },
        LocEntry { id: 331, en: "Plot one unbroken route from the chicken to the coop. Every move costs a step, every feather must be collected, and the route may never revisit a tile. Using a hint caps the level at 2 stars.", es: "Traza una ruta continua de la gallina al gallinero. Cada movimiento cuesta un paso, hay que recoger todas las plumas y no se puede repetir casilla. Usar una pista limita el nivel a 2 estrellas.", fr: "Tracez une route continue de la poule au poulailler. Chaque mouvement coûte un pas, toutes les plumes doivent être ramassées et aucune case ne se répète. Un indice limite le niveau à 2 étoiles.", pt: "Trace uma rota contínua da galinha ao galinheiro. Cada movimento custa um passo, todas as penas devem ser coletadas e nenhuma casa se repete. Usar dica limita o nível a 2 estrelas." },
        LocEntry { id: 332, en: "Settings", es: "Ajustes", fr: "Paramètres", pt: "Ajustes" },
        LocEntry { id: 333, en: "Version", es: "Versión", fr: "Version", pt: "Versão" },
        LocEntry { id: 334, en: "Total Stars", es: "Estrellas Totales", fr: "Étoiles Totales", pt: "Estrelas Totais" },
        LocEntry { id: 335, en: "Turn limit", es: "Límite de giros", fr: "Limite de virages", pt: "Limite de curvas" },
        LocEntry { id: 336, en: "none", es: "ninguno", fr: "aucune", pt: "nenhum" },
    ]
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let dest_path = Path::new(&out_dir).join("obfuscated_strings.rs");
    let mut out = File::create(&dest_path).expect("failed to create obfuscated_strings.rs");

    // Secrets: URLs, Apple ID, Bundle ID, Signing Key material
    write_blob(
        &mut out,
        "SECRET_PRIVACY_URL",
        0x1122_3344_5566_7788,
        b"https://roadoffeathers.com/privacy-policy.html",
    );
    write_blob(
        &mut out,
        "SECRET_SUPPORT_URL",
        0x8877_6655_4433_2211,
        b"https://roadoffeathers.com/support.html",
    );
    write_blob(
        &mut out,
        "SECRET_APP_STORE_URL",
        0xCAFE_BABE_1234_5678,
        b"https://apps.apple.com/app/id6842195404",
    );
    write_blob(
        &mut out,
        "SECRET_APPLE_ID",
        0xDEAD_BEEF_9988_7766,
        b"6842195404",
    );
    write_blob(
        &mut out,
        "SECRET_BUNDLE_ID",
        0x4242_1337_ABCD_EF01,
        b"com.studio.roadoffeathers",
    );
    write_blob(
        &mut out,
        "SECRET_HMAC_PEPPER",
        0xF0E1_D2C3_B4A5_9687,
        b"RoF#2026!6842195404$BarnVault#9c8f7e6d5a4b3c2d",
    );

    let entries = localized_entries();
    writeln!(
        out,
        "pub struct EncEntry {{ pub id: u32, pub lang: u8, pub salt: u64, pub bytes: &'static [u8] }}"
    )
    .unwrap();
    writeln!(out, "pub const LOCALIZED_TABLE: &[EncEntry] = &[").unwrap();

    for entry in &entries {
        let langs: [(u8, &str); 4] = [(0, entry.en), (1, entry.es), (2, entry.fr), (3, entry.pt)];
        for (lang_code, text) in langs {
            let salt = mix64(
                ((entry.id as u64) << 16)
                    ^ ((lang_code as u64).wrapping_mul(0x9E37_79B9))
                    ^ 0x3141_5926_5358_9793,
            );
            let enc = encrypt_bytes(text.as_bytes(), salt);
            write!(
                out,
                "    EncEntry {{ id: {}, lang: {}, salt: 0x{:016X}, bytes: &[",
                entry.id, lang_code, salt
            )
            .unwrap();
            for (i, b) in enc.iter().enumerate() {
                if i > 0 {
                    write!(out, ",").unwrap();
                }
                write!(out, "{b}").unwrap();
            }
            writeln!(out, "] }},").unwrap();
        }
    }
    writeln!(out, "];").unwrap();
}
