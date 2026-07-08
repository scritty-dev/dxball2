import init, { RustGame } from './pkg/dxball2.js';

// ==========================================
// Web Audio Retro Synthesizer
// ==========================================
class WebAudioSynth {
  constructor() {
    this.ctx = null;
    this.musicInterval = null;
    this.isMuted = false;
    this.isPlayingMusic = false;
    this.seqStep = 0;
  }

  init() {
    if (this.ctx) return;
    
    // Create audio context
    const AudioContextClass = window.AudioContext || window.webkitAudioContext;
    this.ctx = new AudioContextClass();
    console.log("Web Audio Context initialized.");
    
    // Start ambient synth loop
    this.startMusicLoop();
  }

  // Generic sound triggers
  play(type) {
    if (!this.ctx || this.isMuted) return;
    
    // Resume context if suspended (browser security)
    if (this.ctx.state === 'suspended') {
      this.ctx.resume();
    }

    try {
      switch (type) {
        case 'hit_normal':
          this.synthesizeHitNormal();
          break;
        case 'hit_hard':
          this.synthesizeHitHard();
          break;
        case 'hit_unbreakable':
          this.synthesizeHitUnbreakable();
          break;
        case 'hit_explode':
          this.synthesizeExplosion();
          break;
        case 'paddle_bounce':
          this.synthesizePaddleBounce();
          break;
        case 'laser_shoot':
          this.synthesizeLaserShoot();
          break;
        case 'powerup_spawn':
          this.synthesizePowerUpSpawn();
          break;
        case 'powerup_catch':
          this.synthesizePowerUpCatch();
          break;
        case 'powerup_death':
          this.synthesizePowerUpDeath();
          break;
        case 'game_over':
          this.synthesizeGameOver();
          break;
        case 'level_complete':
          this.synthesizeLevelComplete();
          break;
      }
    } catch (e) {
      console.warn("Sound trigger error: ", e);
    }
  }

  // Dynamic Synth patches
  synthesizeHitNormal() {
    const osc = this.ctx.createOscillator();
    const gain = this.ctx.createGain();
    
    osc.type = 'triangle';
    osc.frequency.setValueAtTime(450, this.ctx.currentTime);
    osc.frequency.exponentialRampToValueAtTime(900, this.ctx.currentTime + 0.05);
    
    gain.gain.setValueAtTime(0.15, this.ctx.currentTime);
    gain.gain.linearRampToValueAtTime(0.001, this.ctx.currentTime + 0.06);
    
    osc.connect(gain);
    gain.connect(this.ctx.destination);
    
    osc.start();
    osc.stop(this.ctx.currentTime + 0.07);
  }

  synthesizeHitHard() {
    const osc = this.ctx.createOscillator();
    const gain = this.ctx.createGain();
    
    osc.type = 'sawtooth';
    osc.frequency.setValueAtTime(280, this.ctx.currentTime);
    osc.frequency.linearRampToValueAtTime(80, this.ctx.currentTime + 0.12);
    
    gain.gain.setValueAtTime(0.2, this.ctx.currentTime);
    gain.gain.exponentialRampToValueAtTime(0.001, this.ctx.currentTime + 0.13);
    
    osc.connect(gain);
    gain.connect(this.ctx.destination);
    
    osc.start();
    osc.stop(this.ctx.currentTime + 0.14);
  }

  synthesizeHitUnbreakable() {
    const osc = this.ctx.createOscillator();
    const gain = this.ctx.createGain();
    
    osc.type = 'sine';
    osc.frequency.setValueAtTime(140, this.ctx.currentTime);
    
    gain.gain.setValueAtTime(0.25, this.ctx.currentTime);
    gain.gain.linearRampToValueAtTime(0.001, this.ctx.currentTime + 0.04);
    
    osc.connect(gain);
    gain.connect(this.ctx.destination);
    
    osc.start();
    osc.stop(this.ctx.currentTime + 0.05);
  }

  synthesizeExplosion() {
    const bufferSize = this.ctx.sampleRate * 0.8;
    const buffer = this.ctx.createBuffer(1, bufferSize, this.ctx.sampleRate);
    const data = buffer.getChannelData(0);
    
    // Fill buffer with white noise
    for (let i = 0; i < bufferSize; i++) {
      data[i] = Math.random() * 2 - 1;
    }
    
    const noise = this.ctx.createBufferSource();
    noise.buffer = buffer;
    
    // Bandpass filter to sweep down frequency
    const filter = this.ctx.createBiquadFilter();
    filter.type = 'lowpass';
    filter.Q.setValueAtTime(8, this.ctx.currentTime);
    filter.frequency.setValueAtTime(1200, this.ctx.currentTime);
    filter.frequency.exponentialRampToValueAtTime(60, this.ctx.currentTime + 0.6);
    
    const gain = this.ctx.createGain();
    gain.gain.setValueAtTime(0.4, this.ctx.currentTime);
    gain.gain.exponentialRampToValueAtTime(0.001, this.ctx.currentTime + 0.7);
    
    noise.connect(filter);
    filter.connect(gain);
    gain.connect(this.ctx.destination);
    
    noise.start();
  }

  synthesizePaddleBounce() {
    const osc = this.ctx.createOscillator();
    const gain = this.ctx.createGain();
    
    osc.type = 'triangle';
    osc.frequency.setValueAtTime(180, this.ctx.currentTime);
    osc.frequency.exponentialRampToValueAtTime(360, this.ctx.currentTime + 0.08);
    
    gain.gain.setValueAtTime(0.2, this.ctx.currentTime);
    gain.gain.linearRampToValueAtTime(0.001, this.ctx.currentTime + 0.09);
    
    osc.connect(gain);
    gain.connect(this.ctx.destination);
    
    osc.start();
    osc.stop(this.ctx.currentTime + 0.1);
  }

  synthesizeLaserShoot() {
    const osc = this.ctx.createOscillator();
    const gain = this.ctx.createGain();
    
    osc.type = 'sawtooth';
    osc.frequency.setValueAtTime(1000, this.ctx.currentTime);
    osc.frequency.linearRampToValueAtTime(150, this.ctx.currentTime + 0.15);
    
    gain.gain.setValueAtTime(0.12, this.ctx.currentTime);
    gain.gain.linearRampToValueAtTime(0.001, this.ctx.currentTime + 0.16);
    
    osc.connect(gain);
    gain.connect(this.ctx.destination);
    
    osc.start();
    osc.stop(this.ctx.currentTime + 0.17);
  }

  synthesizePowerUpSpawn() {
    const osc = this.ctx.createOscillator();
    const gain = this.ctx.createGain();
    
    osc.type = 'sine';
    
    // Ascending arpeggio chime
    const now = this.ctx.currentTime;
    osc.frequency.setValueAtTime(523.25, now); // C5
    osc.frequency.setValueAtTime(659.25, now + 0.07); // E5
    osc.frequency.setValueAtTime(783.99, now + 0.14); // G5
    
    gain.gain.setValueAtTime(0.15, now);
    gain.gain.linearRampToValueAtTime(0.001, now + 0.25);
    
    osc.connect(gain);
    gain.connect(this.ctx.destination);
    
    osc.start();
    osc.stop(now + 0.26);
  }

  synthesizePowerUpCatch() {
    const now = this.ctx.currentTime;
    
    // Sparkly rapid scales (Multiple short oscillators)
    const notes = [523.25, 659.25, 783.99, 1046.50, 1318.51]; // C5-E5-G5-C6-E6
    notes.forEach((freq, idx) => {
      const osc = this.ctx.createOscillator();
      const gain = this.ctx.createGain();
      
      osc.type = 'sine';
      osc.frequency.setValueAtTime(freq, now + idx * 0.05);
      
      gain.gain.setValueAtTime(0.12, now + idx * 0.05);
      gain.gain.linearRampToValueAtTime(0.001, now + idx * 0.05 + 0.12);
      
      osc.connect(gain);
      gain.connect(this.ctx.destination);
      
      osc.start(now + idx * 0.05);
      osc.stop(now + idx * 0.05 + 0.13);
    });
  }

  synthesizePowerUpDeath() {
    const osc = this.ctx.createOscillator();
    const gain = this.ctx.createGain();
    
    osc.type = 'sawtooth';
    osc.frequency.setValueAtTime(380, this.ctx.currentTime);
    osc.frequency.linearRampToValueAtTime(90, this.ctx.currentTime + 0.45);
    
    gain.gain.setValueAtTime(0.18, this.ctx.currentTime);
    gain.gain.linearRampToValueAtTime(0.001, this.ctx.currentTime + 0.46);
    
    osc.connect(gain);
    gain.connect(this.ctx.destination);
    
    osc.start();
    osc.stop(this.ctx.currentTime + 0.48);
  }

  synthesizeGameOver() {
    const now = this.ctx.currentTime;
    const notes = [261.63, 207.65, 174.61, 155.56, 130.81]; // C4, Ab3, F3, Eb3, C3
    
    notes.forEach((freq, idx) => {
      const osc = this.ctx.createOscillator();
      const gain = this.ctx.createGain();
      
      osc.type = 'triangle';
      osc.frequency.setValueAtTime(freq, now + idx * 0.15);
      
      gain.gain.setValueAtTime(0.18, now + idx * 0.15);
      gain.gain.linearRampToValueAtTime(0.001, now + idx * 0.15 + 0.25);
      
      osc.connect(gain);
      gain.connect(this.ctx.destination);
      
      osc.start(now + idx * 0.15);
      osc.stop(now + idx * 0.15 + 0.26);
    });
  }

  synthesizeLevelComplete() {
    const now = this.ctx.currentTime;
    
    // Triumphant arpeggios
    const notes = [261.63, 329.63, 392.00, 523.25, 659.25, 783.99, 1046.50]; // C4-E4-G4-C5-E5-G5-C6
    notes.forEach((freq, idx) => {
      const osc = this.ctx.createOscillator();
      const gain = this.ctx.createGain();
      
      osc.type = 'sine';
      osc.frequency.setValueAtTime(freq, now + idx * 0.08);
      
      gain.gain.setValueAtTime(0.15, now + idx * 0.08);
      gain.gain.linearRampToValueAtTime(0.001, now + idx * 0.08 + 0.4);
      
      osc.connect(gain);
      gain.connect(this.ctx.destination);
      
      osc.start(now + idx * 0.08);
      osc.stop(now + idx * 0.08 + 0.42);
    });
  }

  // Futuristic Menu / Gameplay synth soundtrack loop
  startMusicLoop() {
    if (this.isPlayingMusic) return;
    this.isPlayingMusic = true;
    
    // Simple synthesized futuristic bass/melody sequence (C-minor/Cyberpunk)
    const basePitches = [65.41, 65.41, 77.78, 77.78, 98.00, 98.00, 87.31, 116.54]; // C2, C2, Eb2, Eb2, G2, G2, F2, Bb2
    const melodyPitches = [
      0, 261.63, 311.13, 0, 392.00, 349.23, 0, 466.16,
      0, 523.25, 466.16, 392.00, 311.13, 349.23, 293.66, 0
    ];

    const tempoMs = 180; // 180ms per 16th note

    this.musicInterval = setInterval(() => {
      if (!this.ctx || this.isMuted) return;
      if (this.ctx.state === 'suspended') return;
      
      const step = this.seqStep;
      
      // Bass sound (once every 2 steps)
      if (step % 2 === 0) {
        const bassPitch = basePitches[Math.floor(step / 2) % basePitches.length];
        const osc = this.ctx.createOscillator();
        const gain = this.ctx.createGain();
        
        osc.type = 'sawtooth';
        osc.frequency.setValueAtTime(bassPitch, this.ctx.currentTime);
        
        // lowpass filter to make the bass warm and thick
        const filter = this.ctx.createBiquadFilter();
        filter.type = 'lowpass';
        filter.frequency.setValueAtTime(180, this.ctx.currentTime);
        
        gain.gain.setValueAtTime(0.12, this.ctx.currentTime);
        gain.gain.linearRampToValueAtTime(0.001, this.ctx.currentTime + 0.3);
        
        osc.connect(filter);
        filter.connect(gain);
        gain.connect(this.ctx.destination);
        
        osc.start();
        osc.stop(this.ctx.currentTime + 0.32);
      }
      
      // Melody sound
      const melodyPitch = melodyPitches[step % melodyPitches.length];
      if (melodyPitch > 0 && Math.random() < 0.85) {
        const osc = this.ctx.createOscillator();
        const gain = this.ctx.createGain();
        
        osc.type = 'triangle';
        osc.frequency.setValueAtTime(melodyPitch, this.ctx.currentTime);
        
        // Echo effect
        const delay = this.ctx.createDelay();
        delay.delayTime.setValueAtTime(0.12, this.ctx.currentTime);
        
        const delayGain = this.ctx.createGain();
        delayGain.gain.setValueAtTime(0.03, this.ctx.currentTime);
        
        gain.gain.setValueAtTime(0.04, this.ctx.currentTime);
        gain.gain.linearRampToValueAtTime(0.001, this.ctx.currentTime + 0.16);
        
        osc.connect(gain);
        gain.connect(this.ctx.destination);
        
        // Wire up delay echo
        gain.connect(delay);
        delay.connect(delayGain);
        delayGain.connect(this.ctx.destination);
        
        osc.start();
        osc.stop(this.ctx.currentTime + 0.18);
      }
      
      this.seqStep = (this.seqStep + 1) % 16;
    }, tempoMs);
  }

  stopMusicLoop() {
    if (this.musicInterval) {
      clearInterval(this.musicInterval);
      this.musicInterval = null;
    }
    this.isPlayingMusic = false;
  }
}

const synth = new WebAudioSynth();
window.playGameSound = (type) => synth.play(type);

// ==========================================
// High Scores Manager
// ==========================================
class HighScores {
  constructor() {
    this.storageKey = 'dxball2_wasm_highscores';
    this.scores = this.load();
  }

  load() {
    const raw = localStorage.getItem(this.storageKey);
    if (raw) {
      try {
        return JSON.parse(raw);
      } catch (e) {}
    }
    return [];
  }

  save() {
    localStorage.setItem(this.storageKey, JSON.stringify(this.scores));
  }

  isEligible(score) {
    if (score <= 0) return false;
    if (this.scores.length < 5) return true;
    return score > this.scores[this.scores.length - 1].score;
  }

  add(name, score) {
    this.scores.push({ name: name.toUpperCase() || 'ANONYMOUS', score });
    this.scores.sort((a, b) => b.score - a.score);
    this.scores = this.scores.slice(0, 8); // Keep top 8
    this.save();
  }

  render() {
    const listEl = document.getElementById('high-scores-list');
    if (!listEl) return;
    
    listEl.innerHTML = '';
    if (this.scores.length === 0) {
      const emptyMsg = document.createElement('div');
      emptyMsg.className = 'no-modifiers';
      emptyMsg.style.marginTop = '20px';
      emptyMsg.textContent = 'No high scores yet';
      listEl.appendChild(emptyMsg);
      return;
    }
    this.scores.forEach((entry, idx) => {
      const row = document.createElement('div');
      row.className = 'score-entry';
      row.innerHTML = `
        <div>
          <span class="score-rank">#${idx + 1}</span>
          <span class="score-name">${entry.name}</span>
        </div>
        <span class="score-num">${entry.score.toLocaleString()}</span>
      `;
      listEl.appendChild(row);
    });
  }
}

const highScores = new HighScores();

// ==========================================
// Main Application Initialization
// ==========================================
async function main() {
  const canvas = document.getElementById('game-canvas');
  const ctx = canvas.getContext('2d');
  
  // Elements
  const loadingOverlay = document.getElementById('loading-overlay');
  const audioOverlay = document.getElementById('audio-overlay');
  const activateAudioBtn = document.getElementById('activate-audio-btn');
  const playSilentBtn = document.getElementById('play-silent-btn');
  const hudSoundToggle = document.getElementById('hud-sound-toggle');
  const scoreVal = document.getElementById('score-val');
  const levelVal = document.getElementById('level-val');
  const livesVal = document.getElementById('lives-val');
  const modifiersList = document.getElementById('modifiers-list');

  // Input state
  const keys = new Set();
  let mouseX = canvas.width / 2;
  let mouseClicked = false;
  let controlType = 'mouse';
  let activeGame = null;

  // Track cursor position inside canvas bounding box
  function updateMousePos(e) {
    const rect = canvas.getBoundingClientRect();
    const scaleX = canvas.width / rect.width;
    mouseX = (e.clientX - rect.left) * scaleX;
    controlType = 'mouse';
  }

  canvas.addEventListener('mousemove', updateMousePos);
  
  canvas.addEventListener('mousedown', (e) => {
    if (e.button === 0) { // Left click
      mouseClicked = true;
    }
  });

  window.addEventListener('keydown', (e) => {
    keys.add(e.key);
    if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      controlType = 'keyboard';
    }
    // Prevent scrolling with arrows or spacebar
    if (['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', ' '].includes(e.key)) {
      e.preventDefault();
    }
    if ((e.key === 'p' || e.key === 'P') && !e.repeat) {
      if (activeGame) {
        activeGame.toggle_pause();
      }
    }
  });

  window.addEventListener('keyup', (e) => {
    keys.delete(e.key);
  });

  // Render High scores sidebar
  highScores.render();

  try {
    // 1. Compile and fetch Rust WASM
    await init();
    console.log("WebAssembly package successfully compiled & loaded.");
    
    // Hide compiler loading spinner, show setup overlay
    loadingOverlay.classList.add('hidden');
    audioOverlay.classList.remove('hidden');
  } catch (error) {
    console.error("WASM compilation failed: ", error);
    loadingOverlay.innerHTML = `
      <h3 style="color:#ff0033">COMPILATION ERROR</h3>
      <p style="color:#a8b2c1">Could not run rust WASM compiler: ${error.message}</p>
    `;
    return;
  }

  // 2. Setup handlers for Audio selection
  async function launchGame(muted) {
    // Disable buttons during setup
    activateAudioBtn.disabled = true;
    playSilentBtn.disabled = true;
    activateAudioBtn.textContent = "LOADING LEVELS...";
    playSilentBtn.textContent = "LOADING LEVELS...";

    try {
      // Initialize synth context
      synth.init();
      synth.isMuted = muted;
      hudSoundToggle.textContent = muted ? '🔇' : '🔊';

      // Instantiate WASM game engine
      const game = new RustGame(canvas.width, canvas.height);
      activeGame = game;
      
      // Fetch level JSON from Rust side
      await game.init_levels();
      console.log("Levels JSON loaded in WASM directly.");

      // Hide overlay
      audioOverlay.classList.add('hidden');

      // State tracker for highscore prompting
      let lastState = 'menu';
      let transitioningLevel = false;

      // Start Game Loop
      let lastTime = performance.now();
      
      function gameLoop(currentTime) {
        const dt = (currentTime - lastTime) / 1000.0;
        const cappedDt = Math.min(dt, 0.1);
        lastTime = currentTime;

        // Map Javascript inputs to Rust engine
        let passMouseX = mouseX;
        if (controlType === 'keyboard') {
          passMouseX = game.get_paddle_x() + game.get_paddle_width() / 2.0;
          mouseX = passMouseX; // sync back to mouse memory
        }
        const keysStr = Array.from(keys).join(',');
        game.update(cappedDt, keysStr, passMouseX, mouseClicked);
        
        // Dynamic mouse cursor visibility based on gameplay state
        const state = game.get_state();
        if (state === 'playing') {
          canvas.style.cursor = 'none';
        } else {
          canvas.style.cursor = 'default';
        }

        // Draw everything
        game.draw(ctx);

        // Reset single-click trigger
        mouseClicked = false;

        // Update HUD stats
        const score = game.get_score();
        const level = game.get_level();
        const lives = game.get_lives();
        const activePowerups = game.get_active_powerups();

        scoreVal.textContent = score.toString().padStart(6, '0');
        levelVal.textContent = state === 'won' ? 'FINISHED' : `${level} / 100`;
        livesVal.textContent = '❤'.repeat(Math.max(0, lives));

        // Update Active Modifiers List panel
        if (activePowerups.trim() === '') {
          modifiersList.innerHTML = '<span class="no-modifiers">No active modifiers</span>';
          modifiersList.classList.add('empty');
        } else {
          modifiersList.classList.remove('empty');
          modifiersList.innerHTML = '';
          activePowerups.split(',').forEach(p => {
            const badge = document.createElement('div');
            badge.className = 'modifier-badge';
            
            // Color coding match
            if (p.includes('[W]') || p.includes('[C]')) badge.className += ' glow-green';
            else if (p.includes('[S]') || p.includes('Death')) badge.className += ' glow-red';
            else if (p.includes('[L]')) badge.className += ' glow-yellow';
            else if (p.includes('[F]')) badge.className += ' glow-orange';
            else if (p.includes('[T]') || p.includes('[P]')) badge.className += ' glow-cyan';
            
            badge.textContent = p.trim();
            modifiersList.appendChild(badge);
          });
        }

        // Automatic level advancement when complete
        if (state === 'complete' && !transitioningLevel) {
          transitioningLevel = true;
          setTimeout(() => {
            if (game.get_state() === 'complete') {
              game.next_level();
            }
            transitioningLevel = false;
          }, 3000); // 3 seconds transition delay
        }

        // Check for Game Over / Victory to prompt high scores
        if (state !== lastState) {
          if ((state === 'gameover' || state === 'won') && highScores.isEligible(score)) {
            setTimeout(() => {
              const name = prompt(`NEW HIGH SCORE: ${score.toLocaleString()}!\nEnter your name:`, 'PLAYER');
              highScores.add(name || 'PLAYER', score);
              highScores.render();
            }, 300);
          }
          lastState = state;
        }

        requestAnimationFrame(gameLoop);
      }

      // Hook up HUD sound toggle
      hudSoundToggle.addEventListener('click', () => {
        synth.isMuted = !synth.isMuted;
        hudSoundToggle.textContent = synth.isMuted ? '🔇' : '🔊';
        
        if (!synth.isMuted && synth.ctx && synth.ctx.state === 'suspended') {
          synth.ctx.resume();
        }
      });

      // Canvas click areas (Start menu buttons selection)
      canvas.addEventListener('click', (e) => {
        const state = game.get_state();
        
        if (state === 'menu') {
          const rect = canvas.getBoundingClientRect();
          const scaleY = canvas.height / rect.height;
          const mouseY = (e.clientY - rect.top) * scaleY;
          
          if (mouseX >= 170 && mouseX <= 430) {
            if (mouseY >= 320 && mouseY <= 370) {
              game.start_game(0); // Classic
            } else if (mouseY >= 385 && mouseY <= 435) {
              game.start_game(1); // Action
            } else if (mouseY >= 450 && mouseY <= 500) {
              game.start_game(2); // Cyber
            }
          }
        } else if (state === 'complete') {
          game.next_level();
        } else if (state === 'gameover' || state === 'won') {
          game.set_state_to_menu();
        }
      });

      // Start the animations loop
      requestAnimationFrame(gameLoop);

    } catch (err) {
      console.error("Failed to initialize game session:", err);
      activateAudioBtn.disabled = false;
      playSilentBtn.disabled = false;
      activateAudioBtn.textContent = "PLAY WITH RETRO SOUND";
      playSilentBtn.textContent = "PLAY SILENTLY";
    }
  }

  // Bind audio overlay controls
  activateAudioBtn.addEventListener('click', () => launchGame(false));
  playSilentBtn.addEventListener('click', () => launchGame(true));
}

main();
