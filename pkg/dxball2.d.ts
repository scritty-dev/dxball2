/* tslint:disable */
/* eslint-disable */

export class RustGame {
    free(): void;
    [Symbol.dispose](): void;
    draw(ctx: CanvasRenderingContext2D): void;
    get_active_powerups(): string;
    get_level(): number;
    get_lives(): number;
    get_paddle_width(): number;
    get_paddle_x(): number;
    get_score(): number;
    get_state(): string;
    init_levels(): Promise<void>;
    constructor(canvas_width: number, canvas_height: number);
    next_level(): void;
    set_state_to_menu(): void;
    start_game(board_set: number): void;
    toggle_pause(): void;
    update(dt: number, keys_str: string, mouse_x: number, mouse_clicked: boolean): string;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_rustgame_free: (a: number, b: number) => void;
    readonly rustgame_draw: (a: number, b: any) => void;
    readonly rustgame_get_active_powerups: (a: number) => [number, number];
    readonly rustgame_get_level: (a: number) => number;
    readonly rustgame_get_lives: (a: number) => number;
    readonly rustgame_get_paddle_width: (a: number) => number;
    readonly rustgame_get_paddle_x: (a: number) => number;
    readonly rustgame_get_score: (a: number) => number;
    readonly rustgame_get_state: (a: number) => [number, number];
    readonly rustgame_init_levels: (a: number) => any;
    readonly rustgame_new: (a: number, b: number) => number;
    readonly rustgame_next_level: (a: number) => void;
    readonly rustgame_set_state_to_menu: (a: number) => void;
    readonly rustgame_start_game: (a: number, b: number) => void;
    readonly rustgame_toggle_pause: (a: number) => void;
    readonly rustgame_update: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly wasm_bindgen__convert__closures_____invoke__h266b16f861b491f8: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen__convert__closures_____invoke__h3bcf985788a8cb6e: (a: number, b: number, c: any, d: any) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
