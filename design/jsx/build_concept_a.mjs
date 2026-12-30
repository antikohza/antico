import fs from 'node:fs';
import path from 'node:path';

const JSX_DIR = path.dirname(new URL(import.meta.url).pathname);
const DESIGN_DIR = path.resolve(JSX_DIR, '..');
const ART_PATH = path.join(DESIGN_DIR, 'art', 'cartridge_label.svg');
const OUT_JSX = path.join(JSX_DIR, 'concept_a.jsx');
const OUT_ARGS = path.join(JSX_DIR, 'concept_a_render_args.json');

let svgMarkup = '';
if (fs.existsSync(ART_PATH)) {
  svgMarkup = fs.readFileSync(ART_PATH, 'utf8').trim();
} else {
  console.warn(`WARN: ${ART_PATH} not found yet — using fallback placeholder`);
  svgMarkup = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 220 120" width="220" height="120"><rect width="220" height="120" rx="4" fill="#2A2C26"/><rect x="12" y="12" width="196" height="96" fill="#E03A2E"/></svg>`;
}

// Helper to escape JSX attribute strings safely
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

// Authentic Code-128 density barcode pattern (38 bars, total ~210px wide)
const barcodeBars = [
  3, 1, 2, 2, 1, 4, 1, 2, 3, 1, 1, 3, 2, 1, 4, 2, 1, 1, 3, 2,
  1, 3, 1, 2, 4, 1, 2, 1, 3, 2, 2, 1, 1, 4, 2, 1, 3, 1, 2, 3
];

function renderBarcode(width = 216, height = 34) {
  let x = 0;
  const rects = [];
  const gap = 2;
  // Scale units to fill width cleanly
  const totalUnits = barcodeBars.reduce((a, b) => a + b, 0) + (barcodeBars.length - 1) * 1.1;
  const unit = width / totalUnits;
  barcodeBars.forEach((u, i) => {
    const bw = Math.max(1.5, +(u * unit).toFixed(1));
    if (i % 2 === 0 || (i % 5 === 0)) {
      rects.push(`<Frame position="absolute" x={${+x.toFixed(1)}} y={0} w={${bw}} h={${height}} bg="#1A1B18" />`);
    }
    x += u * unit + 1.1 * unit;
  });
  return `<Frame name="Barcode" w={${width}} h={${height}} overflow="hidden">${rects.join('')}</Frame>`;
}

function renderScrew(x, y, name = 'Screw') {
  return `
    <Frame name="${name}" position="absolute" x={${x}} y={${y}} w={14} h={14} rounded={7} bg="#C7C0AA" stroke="#8C8570" strokeWidth={1}>
      <Frame position="absolute" x={2} y={2} w={10} h={10} rounded={5} bg="#B5AE97" />
      <Frame position="absolute" x={3} y={6} w={8} h={2} bg="#635E4F" />
      <Frame position="absolute" x={6} y={3} w={2} h={8} bg="#635E4F" />
    </Frame>`;
}

function renderSpeakerGrill(rows = 7, slotW = 74, name = 'Speaker Grill') {
  const slots = [];
  for (let i = 0; i < rows; i++) {
    slots.push(`
      <Frame name="Grill Slot ${i + 1}" w={${slotW}} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={${slotW}} h={4} bg="#262822" rounded={2} />
      </Frame>`);
  }
  return `<Frame name="${name}" flex="col" gap={6} rotate={-28}>${slots.join('')}</Frame>`;
}

function renderDipSwitch(num, label, isOn) {
  const knobY = isOn ? 4 : 36;
  const knobBg = isOn ? '#F5F0E1' : '#CFC8B4';
  const stateColor = isOn ? '#1E5C38' : '#575346';
  const statusBg = isOn ? '#1E5C38' : '#40423B';
  return `
    <Frame name="DIP ${num} ${label}" w={64} h="fill" flex="col" items="center" gap={3}>
      <Text font="Space Mono" size={8} weight="bold" color="#F7F2E4">${num}</Text>
      <Frame name="Track ${num}" w={36} h={64} rounded={3} bg="#171814" stroke="#3D120F" strokeWidth={1}>
        <Frame name="Knob ${num}" position="absolute" x={4} y={${knobY}} w={28} h={24} rounded={2} bg="${knobBg}" stroke="#1A1B18" strokeWidth={1} shadow="0 2 0 #0B0C0A" flex="col" justify="center" items="center" gap={3}>
          <Frame w={18} h={1.5} bg="#8F8874" />
          <Frame w={18} h={1.5} bg="#8F8874" />
        </Frame>
        <Frame position="absolute" x={16} y={${isOn ? 46 : 11}} w={4} h={8} rounded={1} bg="${isOn ? '#3D423A' : '#2C2E28'}" />
      </Frame>
      <Frame w={38} h={12} rounded={2} bg="${statusBg}" flex="row" justify="center" items="center">
        <Text font="Space Mono" size={7.5} weight="bold" color="#FFFFFF">${isOn ? 'ON' : 'OFF'}</Text>
      </Frame>
    </Frame>`;
}

function renderScanlines(w, h) {
  const lines = [];
  for (let y = 4; y < h; y += 6) {
    lines.push(`<Frame position="absolute" x={0} y={${y}} w={${w}} h={1} bg="#000000" opacity={0.14} />`);
  }
  return `<Frame name="CRT Scanlines" position="absolute" x={0} y={0} w={${w}} h={${h}} overflow="hidden">${lines.join('')}</Frame>`;
}

function renderProgressBlocks(count = 20) {
  const blocks = [];
  for (let i = 0; i < count; i++) {
    blocks.push(`<Frame name="Block ${i + 1}" w={20} h={16} rounded={1} bg="#A6F22E" />`);
  }
  return `<Frame name="Progress Matrix" flex="row" gap={3} items="center">${blocks.join('')}</Frame>`;
}

function renderEdgePins(count = 7) {
  const pins = [];
  for (let i = 0; i < count; i++) {
    pins.push(`<Frame name="Pin ${i + 1}" w={8} h={4} rounded={1} bg="${i % 2 === 0 ? '#E0BC53' : '#C29A32'}" />`);
  }
  return `<Frame name="Gold Finger Pins" flex="col" gap={3} items="center">${pins.join('')}</Frame>`;
}

function triRight(color = '#1A1B18', size = 8) {
  return `<Vector w={${size}} h={${size}} d="M1 1 L7 4 L1 7 Z" bg="${color}" />`;
}

function triLeft(color = '#1E5C38', size = 8) {
  return `<Vector w={${size}} h={${size}} d="M7 1 L1 4 L7 7 Z" bg="${color}" />`;
}

function triUp(color = '#A6231B', size = 8) {
  return `<Vector w={${size}} h={${size}} d="M4 1 L7 7 L1 7 Z" bg="${color}" />`;
}

function signalBlocks(count = 4, onColor = '#A6F22E') {
  const bars = [];
  for (let i = 0; i < count; i++) {
    bars.push(`<Frame w={7} h={10} rounded={1} bg="${onColor}" />`);
  }
  return `<Frame name="Signal Meter" flex="row" gap={2} items="center" px={4} py={2} rounded={2} bg="#182218" stroke="#364C23" strokeWidth={1}>${bars.join('')}</Frame>`;
}

function lockIcon(color = '#1E5C38') {
  return `<Vector w={10} h={11} d="M2 5 L2 3.2 C2 1.8 3.2 0.8 5 0.8 C6.8 0.8 8 1.8 8 3.2 L8 5 M1.5 5 L8.5 5 L8.5 10 L1.5 10 Z" stroke="${color}" strokeWidth={1.3} />`;
}

// Inline SVG string will be embedded directly via import_svg on a placeholder frame
// OR written directly as <svg> tag if OpenPencil supports it cleanly. We'll use a named
// placeholder frame AND record its ID? Better: inline it via JS template as literal?
// OpenPencil JSX supports inline <svg> directly inside JSX! Let's sanitize XML prolog/comments.
const cleanSvg = svgMarkup
  .replace(/<\?xml[^>]*\?>/g, '')
  .replace(/<!--[\s\S]*?-->/g, '')
  .replace(/\s+xmlns="[^"]*"/g, '')
  .trim();

// Screen 01 CRT row helper
function crtRow(label, value, extra = '', valueColor = '#A6F22E', extraColor = '#8CC234') {
  return `
    <Frame name="Row ${label}" w="fill" h={24} flex="row" items="center" gap={8}>
      <Text font="Space Mono" size={11} color="#8CC234" w={92}>${label}</Text>
      <Text font="Space Mono" size={11.5} weight="bold" color="${valueColor}" grow={1}>${value}</Text>
      ${extra ? `<Text font="Space Mono" size={10} color="${extraColor}">${extra}</Text>` : ''}
    </Frame>`;
}

// Screen 02 log row helper
function logRow(code, label, detail, detailColor = '#DCE8C8') {
  return `
    <Frame name="Log ${label}" w="fill" h={21} flex="row" items="center" gap={8}>
      <Text font="Space Mono" size={10.5} weight="bold" color="#4BD17E" w={38}>${code}</Text>
      <Text font="Space Mono" size={10.5} color="#A6F22E" w={128}>${label}</Text>
      <Text font="Space Mono" size={10.5} color="${detailColor}" grow={1}>${detail}</Text>
    </Frame>`;
}

// Screen 01 Molded Handheld Chassis
const screen01 = `
<Frame name="Screen 01 — INSERT & CONFIGURE" w={920} h={620} rounded={14} bg="#E9E4D3" stroke="#9B937C" strokeWidth={2} shadow="0 8 0 #9E967E, 0 18 32 #00000055" flex="col" overflow="hidden">
  <!-- Top Molding Lip -->
  <Frame name="Chassis Top Ridge" w="fill" h={42} bg="#E2DCC9" stroke="#BDB6A0" strokeWeights={{ top: 0, right: 0, bottom: 2, left: 0 }} px={20} flex="row" justify="between" items="center">
    <Frame name="Top Left Brand" flex="row" items="center" gap={12}>
      <Frame name="Grip Grooves L" flex="col" gap={3}>
        <Frame w={26} h={2.5} rounded={1} bg="#BFB7A0" />
        <Frame w={26} h={2.5} rounded={1} bg="#BFB7A0" />
        <Frame w={26} h={2.5} rounded={1} bg="#BFB7A0" />
      </Frame>
      <Text font="Silkscreen" size={13} color="#1A1B18" letterSpacing={1}>ANTICO-89</Text>
      <Frame h={16} w={1.5} bg="#ADA68F" />
      <Text font="Space Grotesk" size={10} weight="bold" color="#474439" letterSpacing={1.8}>FIELD LOADER</Text>
      <Frame px={6} py={2} rounded={3} bg="#D0C9B4" stroke="#9E9680" strokeWidth={1}>
        <Text font="Space Mono" size={8.5} weight="bold" color="#262822">REV 01</Text>
      </Frame>
    </Frame>
    <Frame name="Top Right Spec" flex="row" items="center" gap={12}>
      <Text font="Space Mono" size={8.5} color="#474439" letterSpacing={0.6}>DC 5V · WG-TLS · WIN64</Text>
      <Frame name="Power Slide Notch" w={44} h={16} rounded={8} bg="#CFC8B3" stroke="#9B937C" strokeWidth={1} px={2} flex="row" items="center" justify="end">
        <Frame w={18} h={11} rounded={5} bg="#3C3E36" />
      </Frame>
      <Frame name="Grip Grooves R" flex="col" gap={3}>
        <Frame w={26} h={2.5} rounded={1} bg="#BFB7A0" />
        <Frame w={26} h={2.5} rounded={1} bg="#BFB7A0" />
        <Frame w={26} h={2.5} rounded={1} bg="#BFB7A0" />
      </Frame>
    </Frame>
  </Frame>

  <Frame name="Main Deck" w="fill" grow={1} px={20} pt={14} pb={28} flex="row" gap={18}>
    <Frame name="Left Cartridge Bay" w={260} h="fill" flex="col" justify="between">
      <Frame name="ROM Slot Housing" w="fill" h={338} rounded={8} bg="#D8D1BC" stroke="#A69F88" strokeWidth={1.5} p={12} flex="col" gap={10} shadow="inset 0 2 0 #B8B09A">
        <Frame name="Slot Header" w="fill" flex="row" justify="between" items="center">
          <Frame flex="row" items="center" gap={6}>
            ${triRight('#262822', 8)}
            <Text font="Silkscreen" size={9} color="#262822">ROM BAY</Text>
          </Frame>
          <Text font="Space Mono" size={8.5} weight="bold" color="#474439">SLOT A</Text>
        </Frame>

        <Frame name="Slot Well" w="fill" h={194} rounded={6} bg="#20211D" stroke="#0F100E" strokeWidth={2} overflow="hidden">
          <Frame position="absolute" x={0} y={8} w={236} h={4} bg="#131411" />
          <Frame position="absolute" x={0} y={182} w={236} h={4} bg="#131411" />
          <Frame position="absolute" x={222} y={0} w={14} h={194} bg="#141512" />
          <Frame position="absolute" x={214} y={36} w={4} h={122} bg="#3C3626" />

          <Frame name="ROM Cartridge Shell" position="absolute" x={4} y={18} w={224} h={158} rounded={6} bg="#2F322B" stroke="#181915" strokeWidth={2} shadow="4 4 0 #0D0E0B" flex="col" justify="between" pl={12} pr={6} py={7}>
            <Frame w="fill" h={12} flex="row" justify="between" items="center" px={4}>
              <Frame flex="row" gap={3}>
                <Frame w={10} h={4} rounded={1} bg="#1E201B" />
                <Frame w={10} h={4} rounded={1} bg="#1E201B" />
                <Frame w={10} h={4} rounded={1} bg="#1E201B" />
              </Frame>
              <Frame flex="row" items="center" gap={4}>
                <Text font="Space Mono" size={7.5} weight="bold" color="#D6D0BE" letterSpacing={0.6}>ANTICO ROM-01</Text>
                ${triRight('#D6D0BE', 6)}
              </Frame>
            </Frame>
            <Frame name="Cartridge Label Slot" w={202} h={110} rounded={3} bg="#1C1D19" overflow="hidden" flex="row" justify="center" items="center">
              <!-- SVG_LABEL_PLACEHOLDER -->
            </Frame>
            <Frame w="fill" h={10} flex="row" justify="between" items="center" px={6}>
              <Text font="Space Mono" size={7} color="#C9C3B0">ES-01 // WIN64</Text>
              <Text font="Space Mono" size={7} color="#C9C3B0">6.0 MB</Text>
            </Frame>
          </Frame>

          <Frame name="Slot Throat Collar" position="absolute" x={0} y={0} w={10} h={194} bg="#121310" stroke="#363932" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }} />
          <Frame name="Slot Throat Shadow" position="absolute" x={10} y={0} w={8} h={194} bg="#000000" opacity={0.34} />
        </Frame>

        <!-- Printed Label Metadata -->
        <Frame name="Cartridge Meta Plate" w="fill" grow={1} rounded={4} bg="#E6E1CF" stroke="#ADA68F" strokeWidth={1} px={10} py={8} flex="col" justify="between">
          <Frame w="fill" flex="row" justify="between" items="center">
            <Text font="Silkscreen" size={9.5} color="#1A1B18">SPAIN-1 // REV 01</Text>
            <Frame w={8} h={8} rounded={4} bg="#D98218" stroke="#7A4608" strokeWidth={1} />
          </Frame>
          <Frame w="fill" h={1} bg="#C7C0AA" />
          <Frame w="fill" flex="row" justify="between">
            <Text font="Space Mono" size={8.5} color="#4A463A">SHA256</Text>
            <Text font="Space Mono" size={8.5} weight="bold" color="#1A1B18">9F4C ·· A81E</Text>
          </Frame>
          <Frame w="fill" flex="row" justify="between">
            <Text font="Space Mono" size={8.5} color="#4A463A">PAYLOAD</Text>
            <Text font="Space Mono" size={8.5} weight="bold" color="#1A1B18">6.0 MB MSVC</Text>
          </Frame>
          <Frame w="fill" flex="row" justify="between">
            <Text font="Space Mono" size={8.5} color="#4A463A">STATE</Text>
            <Text font="Space Mono" size={8.5} weight="bold" color="#9E3A14">HALF-SEATED</Text>
          </Frame>
        </Frame>
      </Frame>

      <Frame name="Latch Indicator" w="fill" h={38} rounded={5} bg="#CFC8B3" stroke="#9B937C" strokeWidth={1} px={12} flex="row" justify="between" items="center">
        <Frame flex="row" items="center" gap={8}>
          <Frame w={10} h={16} rounded={2} bg="#D98218" stroke="#6E4108" strokeWidth={1} />
          <Text font="Space Mono" size={9.5} weight="bold" color="#1A1B18">SEAT CART TO ARM</Text>
        </Frame>
        ${triRight('#474439', 8)}
      </Frame>

      <Frame name="Lower Left Acoustic Bay" w="fill" h={134} pt={4} px={4} flex="col" justify="between">
        <Frame w="fill" h={106} flex="row" justify="center" items="center">
          ${renderSpeakerGrill(7, 88, 'Acoustic Grill 01')}
        </Frame>
        <Frame w="fill" flex="row" justify="between" items="center" px={4}>
          <Text font="Space Mono" size={8} color="#4A463A">MODEL ANT-89-ES</Text>
          <Text font="Space Mono" size={8} color="#4A463A">SER 00419</Text>
        </Frame>
      </Frame>
    </Frame>

    <!-- RIGHT BAY: Recessed CRT Screen + Physical Control Deck -->
    <Frame name="Right Control Bay" grow={1} h="fill" flex="col" gap={14}>
      <!-- DMG-01 Styled Recessed CRT Bezel -->
      <Frame name="CRT Bezel" w="fill" h={338} roundedTL={10} roundedTR={10} roundedBL={10} roundedBR={34} bg="#33362F" stroke="#1E201B" strokeWidth={2} px={16} pt={12} pb={18} flex="col" gap={10} shadow="inset 0 2 0 #4B4F45">
        <!-- Racing Stripe Header -->
        <Frame name="Bezel Stripes" w="fill" h={18} flex="row" items="center" gap={10}>
          <Frame flex="col" gap={3} grow={1}>
            <Frame w="fill" h={2} bg="#C92E23" />
            <Frame w="fill" h={2} bg="#2B62B5" />
          </Frame>
          <Text font="Space Grotesk" size={8.5} weight="bold" color="#E2DDD0" letterSpacing={1.4}>DOT MATRIX · FIELD TERMINAL 89</Text>
          <Frame flex="col" gap={3} w={56}>
            <Frame w="fill" h={2} bg="#C92E23" />
            <Frame w="fill" h={2} bg="#2B62B5" />
          </Frame>
        </Frame>

        <!-- LED Strip + Olive-Black CRT Screen -->
        <Frame w="fill" grow={1} flex="row" gap={12} items="center">
          <!-- Left Power LED Column -->
          <Frame name="Power LED Strip" w={36} h="fill" flex="col" justify="center" items="center" gap={6}>
            <Frame name="LED Ring" w={14} h={14} rounded={7} bg="#161814" stroke="#4D5246" strokeWidth={1.5} flex="row" justify="center" items="center">
              <Frame w={8} h={8} rounded={4} bg="#7A561A" />
            </Frame>
            <Text font="Space Mono" size={7.5} weight="bold" color="#E2DDD0">PWR</Text>
            <Text font="Space Mono" size={7} color="#B8B3A2">STBY</Text>
          </Frame>

          <!-- CRT Olive-Black Screen -->
          <Frame name="CRT Screen 01" w={514} h={272} rounded={5} bg="#111711" stroke="#080B08" strokeWidth={2} flex="col" overflow="hidden" shadow="inset 0 3 10 #040604">
            <!-- Inverted Phosphor Header -->
            <Frame name="CRT Header Bar" w="fill" h={28} bg="#A6F22E" px={12} flex="row" justify="between" items="center">
              <Text font="Silkscreen" size={10} color="#111711">ANTICO-ROM v1.4</Text>
              <Text font="Space Mono" size={9.5} weight="bold" color="#111711">SLOT: A  ·  STBY</Text>
            </Frame>

            <!-- Phosphor Matrix Content -->
            <Frame name="CRT Content 01" w="fill" grow={1} px={16} py={13} flex="col" justify="between">
              <Frame w="fill" flex="col" gap={7}>
                <Frame name="Row TAILSCALE" w="fill" h={24} flex="row" items="center" gap={8}>
                  <Text font="Space Mono" size={11} color="#8CC234" w={92}>TAILSCALE</Text>
                  <Text font="Space Mono" size={11.5} weight="bold" color="#A6F22E" grow={1}>OK  100.92.14.8</Text>
                  ${signalBlocks(4, '#A6F22E')}
                </Frame>
                <Frame name="Node Input Row" w="fill" h={28} flex="row" items="center" gap={8}>
                  <Text font="Space Mono" size={11} color="#8CC234" w={92}>NODE</Text>
                  <Frame grow={1} h={26} bg="#182218" stroke="#A6F22E" strokeWidth={1.5} rounded={2} px={8} flex="row" items="center" justify="between">
                    <Text font="Space Mono" size={11.5} weight="bold" color="#DDF0BA">spain-1</Text>
                    <Frame w={8} h={14} bg="#A6F22E" />
                  </Frame>
                </Frame>
                ${crtRow('SCOPE', 'C:\\work', '+ exports', '#DDF0BA', '#8CC234')}
                ${crtRow('ALLOW', 'owner@company.com', 'ACL', '#DDF0BA', '#8CC234')}
                ${crtRow('BIND', '127.0.0.1:8765', 'TLS/443', '#DDF0BA', '#8CC234')}
              </Frame>

              <Frame w="fill" flex="col" gap={7}>
                <Frame w="fill" h={1} bg="#2F4221" />
                <Text font="Space Mono" size={10} color="#DDF0BA">&gt; PAYLOAD: antico.exe (6.0 MB) · 30 TOOLS ARMED</Text>
                <Text font="Space Mono" size={10} weight="bold" color="#A6F22E">&gt; SET DIP [1-4] · PRESS RED FLASH TO WRITE</Text>
              </Frame>
            </Frame>

            ${renderScanlines(514, 272)}
          </Frame>
        </Frame>
      </Frame>

      <!-- Control Deck: DIP Switch Bank + Tactile Red FLASH Button -->
      <Frame name="Control Deck 01" w="fill" grow={1} rounded={8} bg="#D8D1BC" stroke="#A69F88" strokeWidth={1.5} p={14} flex="row" gap={16} shadow="inset 0 2 0 #B8B09A">
        <!-- 4-Bank Physical Red DIP Switch Module -->
        <Frame name="DIP Bank Panel" w={318} h="fill" flex="col" justify="between">
          <Frame w="fill" flex="row" justify="between" items="center">
            <Text font="Silkscreen" size={9} color="#1A1B18">HW DIP BANK // POLICY</Text>
            <Frame flex="row" items="center" gap={4}>
              <Text font="Space Mono" size={8.5} weight="bold" color="#A6231B">ON</Text>
              ${triUp('#A6231B', 7)}
            </Frame>
          </Frame>

          <Frame name="DIP Red Casing" w="fill" h={104} rounded={4} bg="#96241C" stroke="#59120D" strokeWidth={2} px={10} py={5} flex="row" justify="between" shadow="0 3 0 #59120D">
            ${renderDipSwitch(1, 'SLEEP-LOCK', true)}
            ${renderDipSwitch(2, 'ARBITRARY', false)}
            ${renderDipSwitch(3, 'ADMIN', false)}
            ${renderDipSwitch(4, 'TAGGED', false)}
          </Frame>

          <!-- Silkscreen Legend Grid -->
          <Frame name="DIP Legends" w="fill" flex="col" gap={2}>
            <Frame w="fill" flex="row" justify="between">
              <Text font="Space Mono" size={8.5} weight="bold" color="#1A1B18">[1] SLEEP-LOCK: ON</Text>
              <Text font="Space Mono" size={8.5} color="#474439">[2] ARBITRARY: OFF</Text>
            </Frame>
            <Frame w="fill" flex="row" justify="between">
              <Text font="Space Mono" size={8.5} color="#474439">[3] ADMIN: OFF</Text>
              <Text font="Space Mono" size={8.5} color="#474439">[4] TAGGED: OFF</Text>
            </Frame>
          </Frame>
        </Frame>

        <!-- Tactile Molded Red FLASH Button Assembly -->
        <Frame name="Action Button Panel" grow={1} h="fill" flex="col" justify="between">
          <!-- Safety Recess Well -->
          <Frame name="FLASH Recess" w="fill" h={112} rounded={8} bg="#C4BDA7" stroke="#9B937C" strokeWidth={1.5} p={10} flex="col" justify="center" items="center" shadow="inset 0 2 0 #A8A18B">
            <!-- 3D Molded Push-Button Base Skirt -->
            <Frame name="FLASH Button" w={212} h={78} rounded={8} bg="#7A1A13" stroke="#4D0F0B" strokeWidth={1.5} pb={6} flex="col" overflow="hidden">
              <Frame name="FLASH Cap" w="fill" grow={1} roundedTL={6} roundedTR={6} roundedBL={6} roundedBR={6} bg="#C92E23" flex="col" justify="center" items="center" gap={2}>
                <Frame position="absolute" x={12} y={3} w={188} h={2} rounded={1} bg="#E56157" opacity={0.7} />
                <Text font="Silkscreen" size={18} color="#FFFFFF" letterSpacing={2}>FLASH</Text>
                <Text font="Space Mono" size={8.5} weight="bold" color="#FFF0E8" letterSpacing={0.6}>WRITE ROM · 6.0 MB</Text>
              </Frame>
            </Frame>
          </Frame>

          <Frame name="Utility Keys" w="fill" flex="row" justify="between" items="center" px={4}>
            <Frame flex="row" gap={10}>
              <Frame name="Key EDIT" w={68} h={28} rounded={4} bg="#232520" stroke="#161713" strokeWidth={1} pb={3} flex="col">
                <Frame w="fill" grow={1} rounded={3} bg="#4A4D44" flex="row" justify="center" items="center">
                  <Text font="Silkscreen" size={8.5} color="#F2EDE0">EDIT</Text>
                </Frame>
              </Frame>
              <Frame name="Key EJECT" w={68} h={28} rounded={4} bg="#232520" stroke="#161713" strokeWidth={1} pb={3} flex="col">
                <Frame w="fill" grow={1} rounded={3} bg="#4A4D44" flex="row" justify="center" items="center">
                  <Text font="Silkscreen" size={8.5} color="#F2EDE0">EJECT</Text>
                </Frame>
              </Frame>
            </Frame>
            <Text font="Space Mono" size={8} color="#474439">FCC: ANT-89</Text>
          </Frame>
        </Frame>
      </Frame>
    </Frame>
  </Frame>

  <Frame name="Bottom Molded Chin 01" position="absolute" x={0} y={594} w={920} h={26} bg="#E0DAC6" stroke="#C4BDA7" strokeWeights={{ top: 1, right: 0, bottom: 0, left: 0 }} px={34} flex="row" justify="between" items="center">
    <Text font="Space Mono" size={7.5} color="#4A463A">ABS-PUTTY MOLDED CHASSIS · ZERO-DEP WIN64 PAYLOAD</Text>
    <Text font="Space Mono" size={7.5} color="#4A463A">SCREEN 01 / 02 — INSERT &amp; CONFIGURE</Text>
  </Frame>
  ${renderScrew(10, 600, 'Screw BL 01')}
  ${renderScrew(896, 600, 'Screw BR 01')}
</Frame>`;

// Screen 02 Flashed // Cart Ejected
const screen02 = `
<Frame name="Screen 02 — FLASHED // CART EJECTED" w={920} h={620} rounded={14} bg="#E9E4D3" stroke="#9B937C" strokeWidth={2} shadow="0 8 0 #9E967E, 0 18 32 #00000055" flex="col" overflow="hidden">
  <!-- Top Molding Lip -->
  <Frame name="Chassis Top Ridge 02" w="fill" h={42} bg="#E2DCC9" stroke="#BDB6A0" strokeWeights={{ top: 0, right: 0, bottom: 2, left: 0 }} px={20} flex="row" justify="between" items="center">
    <Frame name="Top Left Brand 02" flex="row" items="center" gap={12}>
      <Frame name="Grip Grooves L 02" flex="col" gap={3}>
        <Frame w={26} h={2.5} rounded={1} bg="#BFB7A0" />
        <Frame w={26} h={2.5} rounded={1} bg="#BFB7A0" />
        <Frame w={26} h={2.5} rounded={1} bg="#BFB7A0" />
      </Frame>
      <Text font="Silkscreen" size={13} color="#1A1B18" letterSpacing={1}>ANTICO-89</Text>
      <Frame h={16} w={1.5} bg="#ADA68F" />
      <Text font="Space Grotesk" size={10} weight="bold" color="#474439" letterSpacing={1.8}>FIELD LOADER</Text>
      <Frame px={7} py={2} rounded={3} bg="#1E5C38">
        <Text font="Space Mono" size={8.5} weight="bold" color="#FFFFFF">REV 01 · OK</Text>
      </Frame>
    </Frame>
    <Frame name="Top Right Spec 02" flex="row" items="center" gap={12}>
      <Text font="Space Mono" size={8.5} color="#1E5C38" weight="bold" letterSpacing={0.6}>LIVE · TLS/443 ACTIVE</Text>
      <Frame name="Power Slide Notch 02" w={44} h={16} rounded={8} bg="#CFC8B3" stroke="#9B937C" strokeWidth={1} px={2} flex="row" items="center" justify="start">
        <Frame w={18} h={11} rounded={5} bg="#1E5C38" />
      </Frame>
      <Frame name="Grip Grooves R 02" flex="col" gap={3}>
        <Frame w={26} h={2.5} rounded={1} bg="#BFB7A0" />
        <Frame w={26} h={2.5} rounded={1} bg="#BFB7A0" />
        <Frame w={26} h={2.5} rounded={1} bg="#BFB7A0" />
      </Frame>
    </Frame>
  </Frame>

  <Frame name="Main Deck 02" w="fill" grow={1} px={20} pt={14} pb={34} flex="row" gap={18}>
    <Frame name="Left Ejected Bay" w={260} h="fill" flex="col" justify="between">
      <Frame name="Ejected Slot Housing" w="fill" h={154} rounded={8} bg="#D8D1BC" stroke="#A69F88" strokeWidth={1.5} p={12} flex="col" gap={8} shadow="inset 0 2 0 #B8B09A">
        <Frame w="fill" flex="row" justify="between" items="center">
          <Frame flex="row" items="center" gap={6}>
            ${triLeft('#1E5C38', 8)}
            <Text font="Silkscreen" size={9} color="#1E5C38">CART EJECTED</Text>
          </Frame>
          <Frame w={8} h={8} rounded={4} bg="#38B568" stroke="#134E29" strokeWidth={1} />
        </Frame>

        <Frame name="Ejected Slot Well" w="fill" h={86} rounded={6} bg="#20211D" stroke="#0F100E" strokeWidth={2} overflow="hidden">
          <Frame name="Ejected Cart Tail" position="absolute" x={-20} y={12} w={132} h={62} rounded={4} bg="#33362F" stroke="#181915" strokeWidth={2} shadow="4 3 0 #0D0E0B" flex="col" justify="center" pl={28} gap={4}>
            <Text font="Silkscreen" size={8.5} color="#A6F22E">ROM-01</Text>
            <Text font="Space Mono" size={7.5} color="#E2DDD0">UNLATCHED</Text>
          </Frame>
          <Frame name="PCB Connector Tongue" position="absolute" x={110} y={17} w={18} h={52} roundedTR={2} roundedBR={2} bg="#1E4A30" stroke="#0F2618" strokeWidth={1} flex="col" justify="center" items="center">
            ${renderEdgePins(7)}
          </Frame>
          <Text position="absolute" x={140} y={28} font="Space Mono" size={8} color="#9AC9A6">SLOT EMPTY</Text>
          <Text position="absolute" x={140} y={42} font="Space Mono" size={7.5} color="#7CB388">OK · VERIFIED</Text>
        </Frame>

        <Frame w="fill" flex="row" justify="between" items="center">
          <Text font="Space Mono" size={8} weight="bold" color="#1E5C38">SHA256 VERIFIED</Text>
          <Text font="Space Mono" size={8} color="#474439">0 ERRORS</Text>
        </Frame>
      </Frame>

      <!-- HERO: Popped-out Serialized Foil Node Keycard Label -->
      <Frame name="Foil Node Keycard" w="fill" h={258} rounded={5} bg="#E6E1CF" stroke="#252621" strokeWidth={1.5} shadow="4 5 0 #9E967E" flex="col" overflow="hidden">
        <!-- Dark Foil Header Band w/ Gold Ochre Stripe -->
        <Frame name="Keycard Header Band" w="fill" h={34} bg="#23251F" flex="col" justify="between">
          <Frame w="fill" h={4} bg="#D1AA45" />
          <Frame w="fill" grow={1} px={11} flex="row" justify="between" items="center">
            <Text font="Silkscreen" size={9} color="#F2EDE0">NODE KEYCARD</Text>
            <Text font="Space Mono" size={8.5} weight="bold" color="#E6C96E">ES-01</Text>
          </Frame>
        </Frame>

        <!-- Keycard Body -->
        <Frame name="Keycard Body" w="fill" grow={1} p={11} flex="col" justify="between">
          <Frame w="fill" flex="row" justify="between" items="center">
            <Frame flex="col" gap={1}>
              <Text font="Space Mono" size={8} color="#4A463A">ASSIGNED UNIT</Text>
              <Text font="Silkscreen" size={16} color="#1A1B18">spain-1</Text>
            </Frame>
            <Frame px={6} py={3} rounded={2} stroke="#B8281E" strokeWidth={1.5} rotate={-5}>
              <Text font="Silkscreen" size={7.5} color="#B8281E">VERIFIED</Text>
            </Frame>
          </Frame>

          <Frame w="fill" flex="col" gap={2}>
            <Text font="Space Mono" size={8} color="#4A463A">ENDPOINT // TAILSCALE HTTPS</Text>
            <Text font="Space Mono" size={10} weight="bold" color="#1A1B18">https://spain-1.ts.net/ui</Text>
          </Frame>

          <Frame name="Token Plate" w="fill" rounded={3} bg="#D5CFBC" stroke="#9C957F" strokeWidth={1} px={8} py={6} flex="col" gap={2}>
            <Frame w="fill" flex="row" justify="between">
              <Text font="Space Mono" size={8} color="#474439">BEARER TOKEN</Text>
              <Text font="Space Mono" size={8} weight="bold" color="#1E5C38">64-HEX</Text>
            </Frame>
            <Text font="Space Mono" size={11} weight="bold" color="#1A1B18">9f4c •••• •••• a81e</Text>
          </Frame>

          <!-- Crisp Code-128 Style Barcode -->
          <Frame w="fill" flex="col" items="center" gap={4}>
            ${renderBarcode(234, 34)}
            <Frame w="fill" flex="row" justify="between">
              <Text font="Space Mono" size={7.5} color="#474439">SN 0419-ES-8765</Text>
              <Text font="Space Mono" size={7.5} color="#474439">REV 01 · OK</Text>
            </Frame>
          </Frame>
        </Frame>

        <Frame w="fill" h={6} bg="#D0C9B4" stroke="#ADA68F" strokeWeights={{ top: 1, right: 0, bottom: 0, left: 0 }} />
        <Frame name="Notch L" position="absolute" x={-5} y={118} w={10} h={10} rounded={5} bg="#E9E4D3" stroke="#252621" strokeWidth={1.2} />
        <Frame name="Notch R" position="absolute" x={255} y={118} w={10} h={10} rounded={5} bg="#E9E4D3" stroke="#252621" strokeWidth={1.2} />
      </Frame>

      <Frame name="Lower Left Acoustic Bay 02" w="fill" h={104} flex="col" justify="between" px={4}>
        <Frame w="fill" h={82} flex="row" justify="center" items="center">
          ${renderSpeakerGrill(5, 72, 'Acoustic Grill 02')}
        </Frame>
        <Frame w="fill" flex="row" justify="between" items="center" px={4}>
          <Text font="Space Mono" size={8} color="#4A463A">MODEL ANT-89-ES</Text>
          <Text font="Space Mono" size={8} weight="bold" color="#1E5C38">ACTIVE</Text>
        </Frame>
      </Frame>
    </Frame>

    <!-- RIGHT BAY: CRT Verification Matrix + Tactile Action Buttons -->
    <Frame name="Right Output Bay" grow={1} h="fill" flex="col" gap={14}>
      <!-- DMG-01 Styled Recessed CRT Bezel -->
      <Frame name="CRT Bezel 02" w="fill" h={338} roundedTL={10} roundedTR={10} roundedBL={10} roundedBR={34} bg="#33362F" stroke="#1E201B" strokeWidth={2} px={16} pt={12} pb={18} flex="col" gap={10} shadow="inset 0 2 0 #4B4F45">
        <Frame name="Bezel Stripes 02" w="fill" h={18} flex="row" items="center" gap={10}>
          <Frame flex="col" gap={3} grow={1}>
            <Frame w="fill" h={2} bg="#C92E23" />
            <Frame w="fill" h={2} bg="#2B62B5" />
          </Frame>
          <Text font="Space Grotesk" size={8.5} weight="bold" color="#E2DDD0" letterSpacing={1.4}>DOT MATRIX · FIELD TERMINAL 89</Text>
          <Frame flex="col" gap={3} w={56}>
            <Frame w="fill" h={2} bg="#C92E23" />
            <Frame w="fill" h={2} bg="#2B62B5" />
          </Frame>
        </Frame>

        <Frame w="fill" grow={1} flex="row" gap={12} items="center">
          <!-- Left Power LED Column: LIT BRIGHT GREEN -->
          <Frame name="Power LED Strip 02" w={36} h="fill" flex="col" justify="center" items="center" gap={6}>
            <Frame name="LED Ring LIT" w={16} h={16} rounded={8} bg="#122B1B" stroke="#6E7566" strokeWidth={1.5} flex="row" justify="center" items="center">
              <Frame w={10} h={10} rounded={5} bg="#4BD17E">
                <Frame position="absolute" x={2} y={2} w={3} h={3} rounded={1.5} bg="#E6FFEE" />
              </Frame>
            </Frame>
            <Text font="Space Mono" size={7.5} weight="bold" color="#A6F22E">PWR</Text>
            <Text font="Space Mono" size={7} color="#8CC234">LOCK</Text>
          </Frame>

          <!-- CRT Olive-Black Screen -->
          <Frame name="CRT Screen 02" w={514} h={272} rounded={5} bg="#111711" stroke="#080B08" strokeWidth={2} flex="col" overflow="hidden" shadow="inset 0 3 10 #040604">
            <Frame name="CRT Header Bar 02" w="fill" h={28} bg="#A6F22E" px={12} flex="row" justify="between" items="center">
              <Text font="Silkscreen" size={10} color="#111711">FLASH COMPLETE</Text>
              <Text font="Space Mono" size={9.5} weight="bold" color="#111711">SHA256 OK  ·  14ms</Text>
            </Frame>

            <Frame name="CRT Content 02" w="fill" grow={1} px={16} py={12} flex="col" justify="between">
              <!-- Phosphor Block-Progress Matrix -->
              <Frame name="Block Progress Section" w="fill" flex="col" gap={6}>
                <Frame w="fill" flex="row" justify="between" items="center">
                  <Text font="Space Mono" size={9.5} color="#8CC234">WRITE &amp; VERIFY MATRIX</Text>
                  <Text font="Silkscreen" size={10} color="#A6F22E">100% VERIFIED</Text>
                </Frame>
                <Frame w="fill" rounded={3} bg="#0C110C" stroke="#364C23" strokeWidth={1} px={8} py={7} flex="row" justify="center" items="center">
                  ${renderProgressBlocks(20)}
                </Frame>
              </Frame>

              <!-- Verification Log Matrix -->
              <Frame name="Verification Log" w="fill" flex="col" gap={3}>
                ${logRow('[OK]', 'ROM CHECKSUM', 'SHA256 MATCH · 6.0 MB')}
                ${logRow('[OK]', 'TOKEN ISSUED', '64-HEX KEYCARD STAMPED')}
                ${logRow('[OK]', 'ACL LOCKDOWN', 'owner@company.com')}
                ${logRow('[OK]', 'TAILSCALE TLS', 'https://spain-1.ts.net')}
                ${logRow('[OK]', 'WIN SERVICE', 'BOOT: AUTO-RUN')}
                ${logRow('[OK]', 'HEALTHZ 200', '14ms · 30 TOOLS ARMED', '#A6F22E')}
              </Frame>

              <Frame w="fill" flex="col" gap={5}>
                <Frame w="fill" h={1} bg="#2F4221" />
                <Text font="Space Mono" size={10} weight="bold" color="#A6F22E">&gt; UNIT spain-1 ONLINE · KEYCARD EJECTED · COPY BELOW</Text>
              </Frame>
            </Frame>

            ${renderScanlines(514, 272)}
          </Frame>
        </Frame>
      </Frame>

      <!-- Control Deck: Locked Status Strip + Chunky Tactile Copy Keys -->
      <Frame name="Control Deck 02" w="fill" grow={1} rounded={8} bg="#D8D1BC" stroke="#A69F88" strokeWidth={1.5} p={14} flex="col" justify="between" shadow="inset 0 2 0 #B8B09A">
        <!-- Locked DIP Strip -->
        <Frame name="Locked DIP Strip" w="fill" h={38} rounded={5} bg="#CFC8B3" stroke="#9B937C" strokeWidth={1} px={10} flex="row" justify="between" items="center">
          <Frame flex="row" items="center" gap={6}>
            <Text font="Silkscreen" size={8.5} color="#1A1B18">DIP</Text>
            <Frame px={6} py={3} rounded={2} bg="#1E5C38"><Text font="Space Mono" size={8} weight="bold" color="#FFFFFF">1:SLEEP ON</Text></Frame>
            <Frame px={6} py={3} rounded={2} bg="#40423B"><Text font="Space Mono" size={8} color="#F2EDE0">2:ARB OFF</Text></Frame>
            <Frame px={6} py={3} rounded={2} bg="#40423B"><Text font="Space Mono" size={8} color="#F2EDE0">3:ADM OFF</Text></Frame>
            <Frame px={6} py={3} rounded={2} bg="#40423B"><Text font="Space Mono" size={8} color="#F2EDE0">4:TAG OFF</Text></Frame>
          </Frame>
          <Frame flex="row" items="center" gap={5}>
            ${lockIcon('#1E5C38')}
            <Text font="Space Mono" size={8.5} weight="bold" color="#1E5C38">LOCKED</Text>
          </Frame>
        </Frame>

        <Frame name="Action Keycaps" w="fill" h={74} flex="row" gap={12}>
          <Frame name="Btn COPY TOKEN" grow={1} h="fill" rounded={7} bg="#8F8874" stroke="#595446" strokeWidth={1.5} pb={5} flex="col">
            <Frame w="fill" grow={1} rounded={6} bg="#F2EDE0" flex="col" justify="center" items="center" gap={3}>
              <Text font="Silkscreen" size={12} color="#1A1B18">COPY TOKEN</Text>
              <Text font="Space Mono" size={8.5} color="#4A463A">64-HEX BEARER</Text>
            </Frame>
          </Frame>
          <Frame name="Btn COPY MCP" grow={1} h="fill" rounded={7} bg="#1C1E19" stroke="#0F100E" strokeWidth={1.5} pb={5} flex="col">
            <Frame w="fill" grow={1} rounded={6} bg="#383B33" flex="col" justify="center" items="center" gap={3}>
              <Text font="Silkscreen" size={12} color="#F2EDE0">COPY MCP</Text>
              <Text font="Space Mono" size={8.5} color="#D5D0BE">JSON CONFIG</Text>
            </Frame>
          </Frame>
          <Frame name="Btn OPEN UI" grow={1} h="fill" rounded={7} bg="#0E301C" stroke="#092113" strokeWidth={1.5} pb={5} flex="col">
            <Frame w="fill" grow={1} rounded={6} bg="#1E5C38" flex="col" justify="center" items="center" gap={3}>
              <Text font="Silkscreen" size={12} color="#FFFFFF">OPEN /UI</Text>
              <Text font="Space Mono" size={8.5} color="#E6FFEE">LIVE DESKTOP</Text>
            </Frame>
          </Frame>
        </Frame>

        <!-- Micro Utility Strip -->
        <Frame w="fill" flex="row" justify="between" items="center" px={2}>
          <Frame flex="row" gap={10} items="center">
            <Frame px={8} py={4} rounded={3} bg="#C9C1AA" stroke="#8F8874" strokeWidth={1}>
              <Text font="Space Mono" size={8} weight="bold" color="#1A1B18">COPY FLEET</Text>
            </Frame>
            <Frame px={8} py={4} rounded={3} bg="#C9C1AA" stroke="#8F8874" strokeWidth={1}>
              <Text font="Space Mono" size={8} color="#1A1B18">RE-FLASH CART</Text>
            </Frame>
          </Frame>
          <Text font="Space Mono" size={8} color="#474439">READY FOR OPS · ANTICO.TS.NET</Text>
        </Frame>
      </Frame>
    </Frame>
  </Frame>

  <Frame name="Bottom Molded Chin 02" position="absolute" x={0} y={594} w={920} h={26} bg="#E0DAC6" stroke="#C4BDA7" strokeWeights={{ top: 1, right: 0, bottom: 0, left: 0 }} px={34} flex="row" justify="between" items="center">
    <Text font="Space Mono" size={7.5} color="#4A463A">KEYCARD EJECTED · SHA256 MATCH · 30 TOOLS ONLINE</Text>
    <Text font="Space Mono" size={7.5} color="#4A463A">SCREEN 02 / 02 — FLASHED // CART EJECTED</Text>
  </Frame>
  ${renderScrew(10, 600, 'Screw BL 02')}
  ${renderScrew(896, 600, 'Screw BR 02')}
</Frame>`;

const fullJsx = `
<Frame name="Concept A — CARTRIDGE" w={1920} h={700} bg="#1C1D1A" px={26} py={14} flex="col" justify="between">
  <!-- Showcase Header -->
  <Frame name="Concept Header" w="fill" h={24} flex="row" justify="between" items="center">
    <Frame flex="row" items="center" gap={12}>
      <Text font="Silkscreen" size={13} color="#E9E4D3" letterSpacing={0.5}>CONCEPT A // CARTRIDGE</Text>
      <Text font="Space Mono" size={10} color="#8C8778">·</Text>
      <Text font="Space Mono" size={10} color="#B8B29E" letterSpacing={0.8}>1989 FIELD CONSOLE  /  ROM CARTRIDGE LOADER</Text>
    </Frame>
    <Frame flex="row" items="center" gap={10}>
      <Text font="Space Mono" size={10} color="#E9E4D3">01 INSERT &amp; CONFIGURE</Text>
      <Text font="Space Mono" size={10} weight="bold" color="#A6F22E">→</Text>
      <Text font="Space Mono" size={10} weight="bold" color="#A6F22E">02 FLASHED // CART EJECTED</Text>
    </Frame>
  </Frame>

  <!-- Paired Showcase Frames (920 × 620 each) -->
  <Frame name="Paired Screens" w="fill" h={620} flex="row" gap={28} items="center">
    ${screen01}
    ${screen02}
  </Frame>

  <!-- Footer Spec Line -->
  <Frame name="Concept Footer" w="fill" h={16} flex="row" justify="between" items="center">
    <Text font="Space Mono" size={8.5} color="#A6A08E">PALETTE: ABS-PUTTY #E9E4D3  ·  BEVEL #D8D1BC  ·  CRT #111711  ·  PHOSPHOR #A6F22E  ·  TACTILE-RED #C92E23  ·  CARBON #1A1B18</Text>
    <Text font="Space Mono" size={8.5} color="#A6A08E">ANTICO-SETUP.EXE  ·  1920×700  ·  PAIR A-01 / A-02</Text>
  </Frame>
</Frame>`.trim();

// Replace placeholder with inline SVG (stripped XML/comments) and remove all HTML comments from JSX
const finalJsx = fullJsx
  .replace(/<!--\s*SVG_LABEL_PLACEHOLDER\s*-->/, cleanSvg)
  .replace(/<!--[\s\S]*?-->/g, '');

fs.writeFileSync(OUT_JSX, finalJsx, 'utf8');
fs.writeFileSync(OUT_ARGS, JSON.stringify({ jsx: finalJsx }), 'utf8');
console.log(`Wrote ${OUT_JSX} (${finalJsx.length} bytes) and ${OUT_ARGS}`);
