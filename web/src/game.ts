import init, { TyperPunkGame, bundled_texts } from '../wasm/typerpunk_wasm.js';

const ready = init();

export async function createGame() {
    await ready;
    return new TyperPunkGame();
}

export function freeGame(game: TyperPunkGame | null | undefined) {
    if (!game) return;
    try {
        game.free();
    } catch (err) {
        console.error('Error freeing game:', err);
    }
}

export interface Passage {
    category: string;
    content: string;
    attribution?: string;
    language?: string;
    explanation?: string;
}

export async function loadLocalTexts(): Promise<Passage[]> {
    try {
        await ready;
        return JSON.parse(bundled_texts());
    } catch (error) {
        console.error('Failed to load local texts:', error);
        return [];
    }
}
