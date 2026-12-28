<Frame name="Concept A — CARTRIDGE" w={1920} h={700} bg="#1C1D1A" px={26} py={14} flex="col" justify="between">
  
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

  
  <Frame name="Paired Screens" w="fill" h={620} flex="row" gap={28} items="center">
    
<Frame name="Screen 01 — INSERT & CONFIGURE" w={920} h={620} rounded={14} bg="#E9E4D3" stroke="#9B937C" strokeWidth={2} shadow="0 8 0 #9E967E, 0 18 32 #00000055" flex="col" overflow="hidden">
  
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
            <Vector w={8} h={8} d="M1 1 L7 4 L1 7 Z" bg="#262822" />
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
                <Vector w={6} h={6} d="M1 1 L7 4 L1 7 Z" bg="#D6D0BE" />
              </Frame>
            </Frame>
            <Frame name="Cartridge Label Slot" w={202} h={110} rounded={3} bg="#1C1D19" overflow="hidden" flex="row" justify="center" items="center">
              <svg viewBox="0 0 220 120" width="220" height="120">
<rect x="10" y="9" width="204" height="108" rx="6" fill="#0E0F0D" fill-opacity="0.35"/>
<rect x="28" y="106" width="164" height="10" rx="1" fill="#1E2B22" stroke="#111310" stroke-width="1"/>
<rect x="33" y="108" width="5.2" height="8" rx="0.6" fill="#C9A23F"/>
<rect x="33.8" y="108.5" width="1.6" height="6.5" fill="#EED27E"/>
<rect x="41.7" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="42.5" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="50.4" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="51.2" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="59.1" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="59.9" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="67.8" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="68.6" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="76.5" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="77.3" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="85.2" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="86" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="93.9" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="94.7" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="102.6" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="103.4" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="111.3" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="112.1" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="120" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="120.8" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="128.7" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="129.5" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="137.4" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="138.2" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="146.1" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="146.9" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="154.8" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="155.6" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="163.5" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="164.3" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="172.2" y="108" width="5.2" height="7" rx="0.6" fill="#C9A23F"/>
<rect x="173" y="108.5" width="1.6" height="5.5" fill="#EED27E"/>
<rect x="180.9" y="108" width="5.2" height="8" rx="0.6" fill="#C9A23F"/>
<rect x="181.7" y="108.5" width="1.6" height="6.5" fill="#EED27E"/>
<rect x="28" y="106" width="164" height="1.5" fill="#111310"/>
<path d="M 14,5 L 194,5 L 204,15 L 210,15 L 212,17 L 212,104 L 208,108 L 12,108 L 8,104 L 8,11 Z" fill="#CFCBC0" stroke="#1A1B18" stroke-width="1.5" stroke-linejoin="round"/>
<path d="M 15,6.5 L 193.5,6.5 L 203,16 L 210.5,16 L 210.5,103 L 207,106.5 L 13,106.5 L 9.5,103 L 9.5,12 Z" fill="none" stroke="#E5E1D6" stroke-width="1"/>
<rect x="10" y="99" width="200" height="7" fill="#B5B0A3"/>
<rect x="10" y="105" width="200" height="2" fill="#8C877B"/>
<rect x="204" y="17" width="6" height="86" fill="#B9B4A7"/>
<rect x="26" y="10" width="162" height="13" rx="1.5" fill="#BCB7AA" stroke="#8E897D" stroke-width="0.75"/>
<line x1="29" y1="12.5" x2="185" y2="12.5" stroke="#8F8A7E" stroke-width="1"/>
<line x1="29" y1="13.4" x2="185" y2="13.4" stroke="#E6E2D7" stroke-width="0.6"/>
<line x1="29" y1="16" x2="185" y2="16" stroke="#8F8A7E" stroke-width="1"/>
<line x1="29" y1="16.9" x2="185" y2="16.9" stroke="#E6E2D7" stroke-width="0.6"/>
<line x1="29" y1="19.5" x2="185" y2="19.5" stroke="#8F8A7E" stroke-width="1"/>
<line x1="29" y1="20.4" x2="185" y2="20.4" stroke="#E6E2D7" stroke-width="0.6"/>
<rect x="92" y="10" width="36" height="13" rx="1" fill="#CFCBC0" stroke="#8E897D" stroke-width="0.75"/>
<polygon points="110,12 103,20.5 117,20.5" fill="#1A1B18"/>
<polygon points="110,14.2 106.5,19 113.5,19" fill="#E03A2E"/>
<rect x="11.5" y="28" width="10" height="58" rx="1.5" fill="#ABA699" stroke="#7A766B" stroke-width="0.75"/>
<rect x="13" y="32" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="13" y1="35.8" x2="20" y2="35.8" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="13" y="39.6" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="13" y1="43.4" x2="20" y2="43.4" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="13" y="47.2" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="13" y1="51" x2="20" y2="51" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="13" y="54.8" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="13" y1="58.6" x2="20" y2="58.6" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="13" y="62.4" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="13" y1="66.2" x2="20" y2="66.2" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="13" y="70" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="13" y1="73.8" x2="20" y2="73.8" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="13" y="77.6" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="13" y1="81.4" x2="20" y2="81.4" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="198.5" y="28" width="10" height="58" rx="1.5" fill="#ABA699" stroke="#7A766B" stroke-width="0.75"/>
<rect x="200" y="32" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="200" y1="35.8" x2="207" y2="35.8" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="200" y="39.6" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="200" y1="43.4" x2="207" y2="43.4" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="200" y="47.2" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="200" y1="51" x2="207" y2="51" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="200" y="54.8" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="200" y1="58.6" x2="207" y2="58.6" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="200" y="62.4" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="200" y1="66.2" x2="207" y2="66.2" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="200" y="70" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="200" y1="73.8" x2="207" y2="73.8" stroke="#DFDBD0" stroke-width="0.7"/>
<rect x="200" y="77.6" width="7" height="3.2" rx="0.6" fill="#2A2B27"/>
<line x1="200" y1="81.4" x2="207" y2="81.4" stroke="#DFDBD0" stroke-width="0.7"/>
<circle cx="18" cy="96" r="4.2" fill="#8C877B" stroke="#1A1B18" stroke-width="0.8"/>
<circle cx="18" cy="96" r="2.7" fill="#B5B0A3"/>
<line x1="16.1" y1="94.8" x2="19.9" y2="97.2" stroke="#1A1B18" stroke-width="1"/>
<circle cx="202" cy="96" r="4.2" fill="#8C877B" stroke="#1A1B18" stroke-width="0.8"/>
<circle cx="202" cy="96" r="2.7" fill="#B5B0A3"/>
<line x1="200.1" y1="94.8" x2="203.9" y2="97.2" stroke="#1A1B18" stroke-width="1"/>
<rect x="24.5" y="25.5" width="171" height="72" rx="3.5" fill="#9E998C"/>
<rect x="26" y="27" width="168" height="69" rx="2.5" fill="#F2EDE1" stroke="#1A1B18" stroke-width="1.2"/>
<rect x="27" y="28" width="11" height="67" fill="#1A1B18"/>
<rect x="29.5" y="32" width="6" height="6" fill="#E03A2E"/>
<rect x="29.5" y="44" width="6" height="2" fill="#F2EDE1" fill-opacity="0.7"/>
<rect x="29.5" y="49" width="6" height="2" fill="#F2EDE1" fill-opacity="0.7"/>
<rect x="29.5" y="54" width="6" height="2" fill="#F2EDE1" fill-opacity="0.7"/>
<rect x="29.5" y="59" width="6" height="2" fill="#F2EDE1" fill-opacity="0.7"/>
<rect x="29.5" y="79" width="6" height="10" fill="none" stroke="#E03A2E" stroke-width="1"/>
<line x1="29.5" y1="84" x2="35.5" y2="84" stroke="#E03A2E" stroke-width="1"/>
<rect x="38" y="28" width="155" height="15" fill="#1A1B18"/>
<polygon points="38,28 38,37 47,28 38,28" fill="#E03A2E"/>
<polygon points="41,43 50,43 65,28 56,28" fill="#E03A2E"/>
<polygon points="59,43 68,43 83,28 74,28" fill="#E03A2E"/>
<polygon points="77,43 86,43 101,28 92,28" fill="#E03A2E"/>
<polygon points="95,43 104,43 119,28 110,28" fill="#E03A2E"/>
<polygon points="113,43 122,43 137,28 128,28" fill="#E03A2E"/>
<polygon points="131,43 140,43 155,28 146,28" fill="#E03A2E"/>
<polygon points="149,43 158,43 173,28 164,28" fill="#E03A2E"/>
<polygon points="167,43 176,43 191,28 182,28" fill="#E03A2E"/>
<polygon points="193,35 185,43 193,43" fill="#E03A2E"/>
<line x1="38" y1="43" x2="193" y2="43" stroke="#1A1B18" stroke-width="1.2"/>
<rect x="42" y="45" width="147" height="9" fill="#C8C3B6" stroke="#1A1B18" stroke-width="0.9"/>
<rect x="42" y="45.6" width="29.4" height="7.8" fill="#D4CFC3"/>
<rect x="71.4" y="45.6" width="11.76" height="7.8" fill="#F5F2E9"/>
<rect x="83.16" y="45.6" width="20.58" height="7.8" fill="#B5B0A2"/>
<rect x="103.74" y="45.6" width="7.35" height="7.8" fill="#E8E4D8"/>
<rect x="111.09" y="45.6" width="23.52" height="7.8" fill="#CFCAC0"/>
<rect x="134.61" y="45.6" width="10.29" height="7.8" fill="#FAF8F2"/>
<rect x="144.9" y="45.6" width="17.64" height="7.8" fill="#9F9A8D"/>
<rect x="162.54" y="45.6" width="11.76" height="7.8" fill="#E03A2E"/>
<rect x="174.3" y="45.6" width="14.7" height="7.8" fill="#1A1B18"/>
<polygon points="64,53.4 67.5,53.4 72.5,45.6 69,45.6" fill="#FFFFFF" fill-opacity="0.55"/>
<polygon points="110,53.4 113.5,53.4 118.5,45.6 115,45.6" fill="#FFFFFF" fill-opacity="0.55"/>
<polygon points="148,53.4 151.5,53.4 156.5,45.6 153,45.6" fill="#FFFFFF" fill-opacity="0.55"/>
<rect x="40" y="56" width="36.0" height="36.0" fill="#FFFFFF" stroke="#1A1B18" stroke-width="1"/>
<rect x="42" y="58" width="2" height="2" fill="#1A1B18"/>
<rect x="46" y="58" width="2" height="2" fill="#1A1B18"/>
<rect x="50" y="58" width="2" height="2" fill="#1A1B18"/>
<rect x="54" y="58" width="2" height="2" fill="#1A1B18"/>
<rect x="58" y="58" width="2" height="2" fill="#1A1B18"/>
<rect x="62" y="58" width="2" height="2" fill="#1A1B18"/>
<rect x="66" y="58" width="2" height="2" fill="#1A1B18"/>
<rect x="70" y="58" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="60" width="2" height="2" fill="#1A1B18"/>
<rect x="44" y="60" width="2" height="2" fill="#1A1B18"/>
<rect x="46" y="60" width="2" height="2" fill="#1A1B18"/>
<rect x="50" y="60" width="2" height="2" fill="#1A1B18"/>
<rect x="52" y="60" width="2" height="2" fill="#1A1B18"/>
<rect x="56" y="60" width="2" height="2" fill="#1A1B18"/>
<rect x="60" y="60" width="2" height="2" fill="#1A1B18"/>
<rect x="62" y="60" width="2" height="2" fill="#1A1B18"/>
<rect x="68" y="60" width="2" height="2" fill="#1A1B18"/>
<rect x="70" y="60" width="2" height="2" fill="#1A1B18"/>
<rect x="72" y="60" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="62" width="2" height="2" fill="#1A1B18"/>
<rect x="44" y="62" width="2" height="2" fill="#1A1B18"/>
<rect x="46" y="62" width="2" height="2" fill="#1A1B18"/>
<rect x="48" y="62" width="2" height="2" fill="#1A1B18"/>
<rect x="50" y="62" width="2" height="2" fill="#1A1B18"/>
<rect x="58" y="62" width="2" height="2" fill="#1A1B18"/>
<rect x="62" y="62" width="2" height="2" fill="#1A1B18"/>
<rect x="64" y="62" width="2" height="2" fill="#1A1B18"/>
<rect x="68" y="62" width="2" height="2" fill="#1A1B18"/>
<rect x="70" y="62" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="64" width="2" height="2" fill="#1A1B18"/>
<rect x="44" y="64" width="2" height="2" fill="#1A1B18"/>
<rect x="48" y="64" width="2" height="2" fill="#1A1B18"/>
<rect x="52" y="64" width="2" height="2" fill="#1A1B18"/>
<rect x="58" y="64" width="2" height="2" fill="#1A1B18"/>
<rect x="60" y="64" width="2" height="2" fill="#1A1B18"/>
<rect x="62" y="64" width="2" height="2" fill="#1A1B18"/>
<rect x="66" y="64" width="2" height="2" fill="#E03A2E"/>
<rect x="68" y="64" width="2" height="2" fill="#1A1B18"/>
<rect x="72" y="64" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="66" width="2" height="2" fill="#1A1B18"/>
<rect x="44" y="66" width="2" height="2" fill="#1A1B18"/>
<rect x="46" y="66" width="2" height="2" fill="#1A1B18"/>
<rect x="48" y="66" width="2" height="2" fill="#1A1B18"/>
<rect x="50" y="66" width="2" height="2" fill="#1A1B18"/>
<rect x="54" y="66" width="2" height="2" fill="#1A1B18"/>
<rect x="56" y="66" width="2" height="2" fill="#1A1B18"/>
<rect x="58" y="66" width="2" height="2" fill="#1A1B18"/>
<rect x="60" y="66" width="2" height="2" fill="#1A1B18"/>
<rect x="66" y="66" width="2" height="2" fill="#E03A2E"/>
<rect x="68" y="66" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="68" width="2" height="2" fill="#1A1B18"/>
<rect x="48" y="68" width="2" height="2" fill="#1A1B18"/>
<rect x="50" y="68" width="2" height="2" fill="#1A1B18"/>
<rect x="52" y="68" width="2" height="2" fill="#1A1B18"/>
<rect x="58" y="68" width="2" height="2" fill="#1A1B18"/>
<rect x="66" y="68" width="2" height="2" fill="#1A1B18"/>
<rect x="70" y="68" width="2" height="2" fill="#1A1B18"/>
<rect x="72" y="68" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="70" width="2" height="2" fill="#1A1B18"/>
<rect x="44" y="70" width="2" height="2" fill="#1A1B18"/>
<rect x="50" y="70" width="2" height="2" fill="#1A1B18"/>
<rect x="52" y="70" width="2" height="2" fill="#1A1B18"/>
<rect x="56" y="70" width="2" height="2" fill="#1A1B18"/>
<rect x="58" y="70" width="2" height="2" fill="#1A1B18"/>
<rect x="60" y="70" width="2" height="2" fill="#1A1B18"/>
<rect x="64" y="70" width="2" height="2" fill="#1A1B18"/>
<rect x="66" y="70" width="2" height="2" fill="#1A1B18"/>
<rect x="70" y="70" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="72" width="2" height="2" fill="#1A1B18"/>
<rect x="44" y="72" width="2" height="2" fill="#1A1B18"/>
<rect x="46" y="72" width="2" height="2" fill="#1A1B18"/>
<rect x="54" y="72" width="2" height="2" fill="#1A1B18"/>
<rect x="58" y="72" width="2" height="2" fill="#1A1B18"/>
<rect x="60" y="72" width="2" height="2" fill="#1A1B18"/>
<rect x="62" y="72" width="2" height="2" fill="#1A1B18"/>
<rect x="64" y="72" width="2" height="2" fill="#1A1B18"/>
<rect x="68" y="72" width="2" height="2" fill="#1A1B18"/>
<rect x="72" y="72" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="74" width="2" height="2" fill="#1A1B18"/>
<rect x="46" y="74" width="2" height="2" fill="#1A1B18"/>
<rect x="50" y="74" width="2" height="2" fill="#1A1B18"/>
<rect x="52" y="74" width="2" height="2" fill="#1A1B18"/>
<rect x="54" y="74" width="2" height="2" fill="#1A1B18"/>
<rect x="56" y="74" width="2" height="2" fill="#1A1B18"/>
<rect x="62" y="74" width="2" height="2" fill="#1A1B18"/>
<rect x="64" y="74" width="2" height="2" fill="#1A1B18"/>
<rect x="66" y="74" width="2" height="2" fill="#1A1B18"/>
<rect x="68" y="74" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="76" width="2" height="2" fill="#1A1B18"/>
<rect x="46" y="76" width="2" height="2" fill="#1A1B18"/>
<rect x="50" y="76" width="2" height="2" fill="#1A1B18"/>
<rect x="52" y="76" width="2" height="2" fill="#1A1B18"/>
<rect x="54" y="76" width="2" height="2" fill="#1A1B18"/>
<rect x="58" y="76" width="2" height="2" fill="#1A1B18"/>
<rect x="60" y="76" width="2" height="2" fill="#1A1B18"/>
<rect x="66" y="76" width="2" height="2" fill="#1A1B18"/>
<rect x="70" y="76" width="2" height="2" fill="#1A1B18"/>
<rect x="72" y="76" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="78" width="2" height="2" fill="#1A1B18"/>
<rect x="48" y="78" width="2" height="2" fill="#1A1B18"/>
<rect x="50" y="78" width="2" height="2" fill="#1A1B18"/>
<rect x="52" y="78" width="2" height="2" fill="#1A1B18"/>
<rect x="58" y="78" width="2" height="2" fill="#1A1B18"/>
<rect x="62" y="78" width="2" height="2" fill="#1A1B18"/>
<rect x="64" y="78" width="2" height="2" fill="#1A1B18"/>
<rect x="68" y="78" width="2" height="2" fill="#1A1B18"/>
<rect x="70" y="78" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="80" width="2" height="2" fill="#1A1B18"/>
<rect x="46" y="80" width="2" height="2" fill="#1A1B18"/>
<rect x="52" y="80" width="2" height="2" fill="#1A1B18"/>
<rect x="54" y="80" width="2" height="2" fill="#1A1B18"/>
<rect x="56" y="80" width="2" height="2" fill="#1A1B18"/>
<rect x="58" y="80" width="2" height="2" fill="#1A1B18"/>
<rect x="62" y="80" width="2" height="2" fill="#1A1B18"/>
<rect x="70" y="80" width="2" height="2" fill="#1A1B18"/>
<rect x="72" y="80" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="82" width="2" height="2" fill="#1A1B18"/>
<rect x="50" y="82" width="2" height="2" fill="#1A1B18"/>
<rect x="66" y="82" width="2" height="2" fill="#1A1B18"/>
<rect x="68" y="82" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="84" width="2" height="2" fill="#1A1B18"/>
<rect x="44" y="84" width="2" height="2" fill="#1A1B18"/>
<rect x="54" y="84" width="2" height="2" fill="#1A1B18"/>
<rect x="60" y="84" width="2" height="2" fill="#1A1B18"/>
<rect x="64" y="84" width="2" height="2" fill="#1A1B18"/>
<rect x="66" y="84" width="2" height="2" fill="#1A1B18"/>
<rect x="68" y="84" width="2" height="2" fill="#1A1B18"/>
<rect x="70" y="84" width="2" height="2" fill="#1A1B18"/>
<rect x="72" y="84" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="86" width="2" height="2" fill="#1A1B18"/>
<rect x="44" y="86" width="2" height="2" fill="#1A1B18"/>
<rect x="48" y="86" width="2" height="2" fill="#1A1B18"/>
<rect x="52" y="86" width="2" height="2" fill="#1A1B18"/>
<rect x="54" y="86" width="2" height="2" fill="#1A1B18"/>
<rect x="56" y="86" width="2" height="2" fill="#1A1B18"/>
<rect x="58" y="86" width="2" height="2" fill="#1A1B18"/>
<rect x="70" y="86" width="2" height="2" fill="#1A1B18"/>
<rect x="42" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="44" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="46" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="48" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="50" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="52" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="54" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="56" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="58" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="60" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="62" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="64" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="66" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="68" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="70" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="72" y="88" width="2" height="2" fill="#1A1B18"/>
<rect x="83" y="58" width="32" height="5" fill="#1A1B18"/>
<rect x="118" y="58" width="11" height="5" fill="#E03A2E"/>
<rect x="83" y="66" width="20" height="3" fill="#6B685F"/>
<rect x="106" y="66" width="23" height="3" fill="#B5B0A3"/>
<rect x="83" y="72" width="46" height="19" fill="#E7E2D6" stroke="#1A1B18" stroke-width="0.9"/>
<rect x="86" y="85" width="3.2" height="4" fill="#1A1B18"/>
<rect x="90.6" y="82" width="3.2" height="7" fill="#1A1B18"/>
<rect x="95.2" y="79" width="3.2" height="10" fill="#1A1B18"/>
<rect x="99.8" y="83" width="3.2" height="6" fill="#1A1B18"/>
<rect x="104.4" y="76" width="3.2" height="13" fill="#1A1B18"/>
<rect x="109" y="74" width="3.2" height="15" fill="#1A1B18"/>
<rect x="113.6" y="80" width="3.2" height="9" fill="#1A1B18"/>
<rect x="118.2" y="77" width="3.2" height="12" fill="#E03A2E"/>
<rect x="122.8" y="74" width="3.2" height="15" fill="#E03A2E"/>
<rect x="133" y="56" width="57" height="36" fill="#FFFFFF" stroke="#1A1B18" stroke-width="0.9"/>
<rect x="136" y="58" width="1.54" height="31" fill="#1A1B18"/>
<rect x="138.64" y="58" width="1.54" height="31" fill="#1A1B18"/>
<rect x="141.73" y="58" width="1.32" height="26" fill="#1A1B18"/>
<rect x="145.25" y="58" width="0.99" height="26" fill="#1A1B18"/>
<rect x="147.9" y="58" width="1.1" height="26" fill="#1A1B18"/>
<rect x="151.42" y="58" width="0.99" height="26" fill="#1A1B18"/>
<rect x="153.95" y="58" width="1.76" height="26" fill="#1A1B18"/>
<rect x="156.71" y="58" width="1.32" height="31" fill="#1A1B18"/>
<rect x="159.35" y="58" width="1.32" height="31" fill="#1A1B18"/>
<rect x="162.66" y="58" width="1.1" height="26" fill="#1A1B18"/>
<rect x="166.07" y="58" width="0.99" height="26" fill="#1A1B18"/>
<rect x="168.6" y="58" width="1.1" height="26" fill="#1A1B18"/>
<rect x="171.91" y="58" width="1.43" height="26" fill="#1A1B18"/>
<rect x="174.33" y="58" width="1.76" height="26" fill="#1A1B18"/>
<rect x="177.2" y="58" width="1.98" height="26" fill="#1A1B18"/>
<rect x="180.39" y="58" width="1.32" height="26" fill="#1A1B18"/>
<rect x="182.81" y="58" width="1.54" height="31" fill="#1A1B18"/>
<rect x="185.46" y="58" width="1.54" height="31" fill="#1A1B18"/>
<rect x="141" y="86" width="13" height="2" fill="#E03A2E"/>
<rect x="157" y="86" width="10" height="2" fill="#1A1B18"/>
<rect x="170" y="86" width="12" height="2" fill="#1A1B18"/>
<line x1="42" y1="93" x2="188" y2="93" stroke="#E03A2E" stroke-width="1"/>
</svg>
            </Frame>
            <Frame w="fill" h={10} flex="row" justify="between" items="center" px={6}>
              <Text font="Space Mono" size={7} color="#C9C3B0">ES-01 // WIN64</Text>
              <Text font="Space Mono" size={7} color="#C9C3B0">6.0 MB</Text>
            </Frame>
          </Frame>

          <Frame name="Slot Throat Collar" position="absolute" x={0} y={0} w={10} h={194} bg="#121310" stroke="#363932" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }} />
          <Frame name="Slot Throat Shadow" position="absolute" x={10} y={0} w={8} h={194} bg="#000000" opacity={0.34} />
        </Frame>

        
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
        <Vector w={8} h={8} d="M1 1 L7 4 L1 7 Z" bg="#474439" />
      </Frame>

      <Frame name="Lower Left Acoustic Bay" w="fill" h={134} pt={4} px={4} flex="col" justify="between">
        <Frame w="fill" h={106} flex="row" justify="center" items="center">
          <Frame name="Acoustic Grill 01" flex="col" gap={6} rotate={-28}>
      <Frame name="Grill Slot 1" w={88} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={88} h={4} bg="#262822" rounded={2} />
      </Frame>
      <Frame name="Grill Slot 2" w={88} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={88} h={4} bg="#262822" rounded={2} />
      </Frame>
      <Frame name="Grill Slot 3" w={88} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={88} h={4} bg="#262822" rounded={2} />
      </Frame>
      <Frame name="Grill Slot 4" w={88} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={88} h={4} bg="#262822" rounded={2} />
      </Frame>
      <Frame name="Grill Slot 5" w={88} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={88} h={4} bg="#262822" rounded={2} />
      </Frame>
      <Frame name="Grill Slot 6" w={88} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={88} h={4} bg="#262822" rounded={2} />
      </Frame>
      <Frame name="Grill Slot 7" w={88} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={88} h={4} bg="#262822" rounded={2} />
      </Frame></Frame>
        </Frame>
        <Frame w="fill" flex="row" justify="between" items="center" px={4}>
          <Text font="Space Mono" size={8} color="#4A463A">MODEL ANT-89-ES</Text>
          <Text font="Space Mono" size={8} color="#4A463A">SER 00419</Text>
        </Frame>
      </Frame>
    </Frame>

    
    <Frame name="Right Control Bay" grow={1} h="fill" flex="col" gap={14}>
      
      <Frame name="CRT Bezel" w="fill" h={338} roundedTL={10} roundedTR={10} roundedBL={10} roundedBR={34} bg="#33362F" stroke="#1E201B" strokeWidth={2} px={16} pt={12} pb={18} flex="col" gap={10} shadow="inset 0 2 0 #4B4F45">
        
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

        
        <Frame w="fill" grow={1} flex="row" gap={12} items="center">
          
          <Frame name="Power LED Strip" w={36} h="fill" flex="col" justify="center" items="center" gap={6}>
            <Frame name="LED Ring" w={14} h={14} rounded={7} bg="#161814" stroke="#4D5246" strokeWidth={1.5} flex="row" justify="center" items="center">
              <Frame w={8} h={8} rounded={4} bg="#7A561A" />
            </Frame>
            <Text font="Space Mono" size={7.5} weight="bold" color="#E2DDD0">PWR</Text>
            <Text font="Space Mono" size={7} color="#B8B3A2">STBY</Text>
          </Frame>

          
          <Frame name="CRT Screen 01" w={514} h={272} rounded={5} bg="#111711" stroke="#080B08" strokeWidth={2} flex="col" overflow="hidden" shadow="inset 0 3 10 #040604">
            
            <Frame name="CRT Header Bar" w="fill" h={28} bg="#A6F22E" px={12} flex="row" justify="between" items="center">
              <Text font="Silkscreen" size={10} color="#111711">ANTICO-ROM v1.4</Text>
              <Text font="Space Mono" size={9.5} weight="bold" color="#111711">SLOT: A  ·  STBY</Text>
            </Frame>

            
            <Frame name="CRT Content 01" w="fill" grow={1} px={16} py={13} flex="col" justify="between">
              <Frame w="fill" flex="col" gap={7}>
                <Frame name="Row TAILSCALE" w="fill" h={24} flex="row" items="center" gap={8}>
                  <Text font="Space Mono" size={11} color="#8CC234" w={92}>TAILSCALE</Text>
                  <Text font="Space Mono" size={11.5} weight="bold" color="#A6F22E" grow={1}>OK  100.92.14.8</Text>
                  <Frame name="Signal Meter" flex="row" gap={2} items="center" px={4} py={2} rounded={2} bg="#182218" stroke="#364C23" strokeWidth={1}><Frame w={7} h={10} rounded={1} bg="#A6F22E" /><Frame w={7} h={10} rounded={1} bg="#A6F22E" /><Frame w={7} h={10} rounded={1} bg="#A6F22E" /><Frame w={7} h={10} rounded={1} bg="#A6F22E" /></Frame>
                </Frame>
                <Frame name="Node Input Row" w="fill" h={28} flex="row" items="center" gap={8}>
                  <Text font="Space Mono" size={11} color="#8CC234" w={92}>NODE</Text>
                  <Frame grow={1} h={26} bg="#182218" stroke="#A6F22E" strokeWidth={1.5} rounded={2} px={8} flex="row" items="center" justify="between">
                    <Text font="Space Mono" size={11.5} weight="bold" color="#DDF0BA">spain-1</Text>
                    <Frame w={8} h={14} bg="#A6F22E" />
                  </Frame>
                </Frame>
                
    <Frame name="Row SCOPE" w="fill" h={24} flex="row" items="center" gap={8}>
      <Text font="Space Mono" size={11} color="#8CC234" w={92}>SCOPE</Text>
      <Text font="Space Mono" size={11.5} weight="bold" color="#DDF0BA" grow={1}>C:\work</Text>
      <Text font="Space Mono" size={10} color="#8CC234">+ exports</Text>
    </Frame>
                
    <Frame name="Row ALLOW" w="fill" h={24} flex="row" items="center" gap={8}>
      <Text font="Space Mono" size={11} color="#8CC234" w={92}>ALLOW</Text>
      <Text font="Space Mono" size={11.5} weight="bold" color="#DDF0BA" grow={1}>owner@company.com</Text>
      <Text font="Space Mono" size={10} color="#8CC234">ACL</Text>
    </Frame>
                
    <Frame name="Row BIND" w="fill" h={24} flex="row" items="center" gap={8}>
      <Text font="Space Mono" size={11} color="#8CC234" w={92}>BIND</Text>
      <Text font="Space Mono" size={11.5} weight="bold" color="#DDF0BA" grow={1}>127.0.0.1:8765</Text>
      <Text font="Space Mono" size={10} color="#8CC234">TLS/443</Text>
    </Frame>
              </Frame>

              <Frame w="fill" flex="col" gap={7}>
                <Frame w="fill" h={1} bg="#2F4221" />
                <Text font="Space Mono" size={10} color="#DDF0BA">&gt; PAYLOAD: antico.exe (6.0 MB) · 30 TOOLS ARMED</Text>
                <Text font="Space Mono" size={10} weight="bold" color="#A6F22E">&gt; SET DIP [1-4] · PRESS RED FLASH TO WRITE</Text>
              </Frame>
            </Frame>

            <Frame name="CRT Scanlines" position="absolute" x={0} y={0} w={514} h={272} overflow="hidden"><Frame position="absolute" x={0} y={4} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={10} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={16} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={22} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={28} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={34} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={40} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={46} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={52} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={58} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={64} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={70} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={76} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={82} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={88} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={94} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={100} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={106} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={112} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={118} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={124} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={130} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={136} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={142} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={148} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={154} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={160} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={166} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={172} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={178} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={184} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={190} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={196} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={202} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={208} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={214} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={220} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={226} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={232} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={238} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={244} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={250} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={256} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={262} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={268} w={514} h={1} bg="#000000" opacity={0.14} /></Frame>
          </Frame>
        </Frame>
      </Frame>

      
      <Frame name="Control Deck 01" w="fill" grow={1} rounded={8} bg="#D8D1BC" stroke="#A69F88" strokeWidth={1.5} p={14} flex="row" gap={16} shadow="inset 0 2 0 #B8B09A">
        
        <Frame name="DIP Bank Panel" w={318} h="fill" flex="col" justify="between">
          <Frame w="fill" flex="row" justify="between" items="center">
            <Text font="Silkscreen" size={9} color="#1A1B18">HW DIP BANK // POLICY</Text>
            <Frame flex="row" items="center" gap={4}>
              <Text font="Space Mono" size={8.5} weight="bold" color="#A6231B">ON</Text>
              <Vector w={7} h={7} d="M4 1 L7 7 L1 7 Z" bg="#A6231B" />
            </Frame>
          </Frame>

          <Frame name="DIP Red Casing" w="fill" h={104} rounded={4} bg="#96241C" stroke="#59120D" strokeWidth={2} px={10} py={5} flex="row" justify="between" shadow="0 3 0 #59120D">
            
    <Frame name="DIP 1 SLEEP-LOCK" w={64} h="fill" flex="col" items="center" gap={3}>
      <Text font="Space Mono" size={8} weight="bold" color="#F7F2E4">1</Text>
      <Frame name="Track 1" w={36} h={64} rounded={3} bg="#171814" stroke="#3D120F" strokeWidth={1}>
        <Frame name="Knob 1" position="absolute" x={4} y={4} w={28} h={24} rounded={2} bg="#F5F0E1" stroke="#1A1B18" strokeWidth={1} shadow="0 2 0 #0B0C0A" flex="col" justify="center" items="center" gap={3}>
          <Frame w={18} h={1.5} bg="#8F8874" />
          <Frame w={18} h={1.5} bg="#8F8874" />
        </Frame>
        <Frame position="absolute" x={16} y={46} w={4} h={8} rounded={1} bg="#3D423A" />
      </Frame>
      <Frame w={38} h={12} rounded={2} bg="#1E5C38" flex="row" justify="center" items="center">
        <Text font="Space Mono" size={7.5} weight="bold" color="#FFFFFF">ON</Text>
      </Frame>
    </Frame>
            
    <Frame name="DIP 2 ARBITRARY" w={64} h="fill" flex="col" items="center" gap={3}>
      <Text font="Space Mono" size={8} weight="bold" color="#F7F2E4">2</Text>
      <Frame name="Track 2" w={36} h={64} rounded={3} bg="#171814" stroke="#3D120F" strokeWidth={1}>
        <Frame name="Knob 2" position="absolute" x={4} y={36} w={28} h={24} rounded={2} bg="#CFC8B4" stroke="#1A1B18" strokeWidth={1} shadow="0 2 0 #0B0C0A" flex="col" justify="center" items="center" gap={3}>
          <Frame w={18} h={1.5} bg="#8F8874" />
          <Frame w={18} h={1.5} bg="#8F8874" />
        </Frame>
        <Frame position="absolute" x={16} y={11} w={4} h={8} rounded={1} bg="#2C2E28" />
      </Frame>
      <Frame w={38} h={12} rounded={2} bg="#40423B" flex="row" justify="center" items="center">
        <Text font="Space Mono" size={7.5} weight="bold" color="#FFFFFF">OFF</Text>
      </Frame>
    </Frame>
            
    <Frame name="DIP 3 ADMIN" w={64} h="fill" flex="col" items="center" gap={3}>
      <Text font="Space Mono" size={8} weight="bold" color="#F7F2E4">3</Text>
      <Frame name="Track 3" w={36} h={64} rounded={3} bg="#171814" stroke="#3D120F" strokeWidth={1}>
        <Frame name="Knob 3" position="absolute" x={4} y={36} w={28} h={24} rounded={2} bg="#CFC8B4" stroke="#1A1B18" strokeWidth={1} shadow="0 2 0 #0B0C0A" flex="col" justify="center" items="center" gap={3}>
          <Frame w={18} h={1.5} bg="#8F8874" />
          <Frame w={18} h={1.5} bg="#8F8874" />
        </Frame>
        <Frame position="absolute" x={16} y={11} w={4} h={8} rounded={1} bg="#2C2E28" />
      </Frame>
      <Frame w={38} h={12} rounded={2} bg="#40423B" flex="row" justify="center" items="center">
        <Text font="Space Mono" size={7.5} weight="bold" color="#FFFFFF">OFF</Text>
      </Frame>
    </Frame>
            
    <Frame name="DIP 4 TAGGED" w={64} h="fill" flex="col" items="center" gap={3}>
      <Text font="Space Mono" size={8} weight="bold" color="#F7F2E4">4</Text>
      <Frame name="Track 4" w={36} h={64} rounded={3} bg="#171814" stroke="#3D120F" strokeWidth={1}>
        <Frame name="Knob 4" position="absolute" x={4} y={36} w={28} h={24} rounded={2} bg="#CFC8B4" stroke="#1A1B18" strokeWidth={1} shadow="0 2 0 #0B0C0A" flex="col" justify="center" items="center" gap={3}>
          <Frame w={18} h={1.5} bg="#8F8874" />
          <Frame w={18} h={1.5} bg="#8F8874" />
        </Frame>
        <Frame position="absolute" x={16} y={11} w={4} h={8} rounded={1} bg="#2C2E28" />
      </Frame>
      <Frame w={38} h={12} rounded={2} bg="#40423B" flex="row" justify="center" items="center">
        <Text font="Space Mono" size={7.5} weight="bold" color="#FFFFFF">OFF</Text>
      </Frame>
    </Frame>
          </Frame>

          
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

        
        <Frame name="Action Button Panel" grow={1} h="fill" flex="col" justify="between">
          
          <Frame name="FLASH Recess" w="fill" h={112} rounded={8} bg="#C4BDA7" stroke="#9B937C" strokeWidth={1.5} p={10} flex="col" justify="center" items="center" shadow="inset 0 2 0 #A8A18B">
            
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
  
    <Frame name="Screw BL 01" position="absolute" x={10} y={600} w={14} h={14} rounded={7} bg="#C7C0AA" stroke="#8C8570" strokeWidth={1}>
      <Frame position="absolute" x={2} y={2} w={10} h={10} rounded={5} bg="#B5AE97" />
      <Frame position="absolute" x={3} y={6} w={8} h={2} bg="#635E4F" />
      <Frame position="absolute" x={6} y={3} w={2} h={8} bg="#635E4F" />
    </Frame>
  
    <Frame name="Screw BR 01" position="absolute" x={896} y={600} w={14} h={14} rounded={7} bg="#C7C0AA" stroke="#8C8570" strokeWidth={1}>
      <Frame position="absolute" x={2} y={2} w={10} h={10} rounded={5} bg="#B5AE97" />
      <Frame position="absolute" x={3} y={6} w={8} h={2} bg="#635E4F" />
      <Frame position="absolute" x={6} y={3} w={2} h={8} bg="#635E4F" />
    </Frame>
</Frame>
    
<Frame name="Screen 02 — FLASHED // CART EJECTED" w={920} h={620} rounded={14} bg="#E9E4D3" stroke="#9B937C" strokeWidth={2} shadow="0 8 0 #9E967E, 0 18 32 #00000055" flex="col" overflow="hidden">
  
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
            <Vector w={8} h={8} d="M7 1 L1 4 L7 7 Z" bg="#1E5C38" />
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
            <Frame name="Gold Finger Pins" flex="col" gap={3} items="center"><Frame name="Pin 1" w={8} h={4} rounded={1} bg="#E0BC53" /><Frame name="Pin 2" w={8} h={4} rounded={1} bg="#C29A32" /><Frame name="Pin 3" w={8} h={4} rounded={1} bg="#E0BC53" /><Frame name="Pin 4" w={8} h={4} rounded={1} bg="#C29A32" /><Frame name="Pin 5" w={8} h={4} rounded={1} bg="#E0BC53" /><Frame name="Pin 6" w={8} h={4} rounded={1} bg="#C29A32" /><Frame name="Pin 7" w={8} h={4} rounded={1} bg="#E0BC53" /></Frame>
          </Frame>
          <Text position="absolute" x={140} y={28} font="Space Mono" size={8} color="#9AC9A6">SLOT EMPTY</Text>
          <Text position="absolute" x={140} y={42} font="Space Mono" size={7.5} color="#7CB388">OK · VERIFIED</Text>
        </Frame>

        <Frame w="fill" flex="row" justify="between" items="center">
          <Text font="Space Mono" size={8} weight="bold" color="#1E5C38">SHA256 VERIFIED</Text>
          <Text font="Space Mono" size={8} color="#474439">0 ERRORS</Text>
        </Frame>
      </Frame>

      
      <Frame name="Foil Node Keycard" w="fill" h={258} rounded={5} bg="#E6E1CF" stroke="#252621" strokeWidth={1.5} shadow="4 5 0 #9E967E" flex="col" overflow="hidden">
        
        <Frame name="Keycard Header Band" w="fill" h={34} bg="#23251F" flex="col" justify="between">
          <Frame w="fill" h={4} bg="#D1AA45" />
          <Frame w="fill" grow={1} px={11} flex="row" justify="between" items="center">
            <Text font="Silkscreen" size={9} color="#F2EDE0">NODE KEYCARD</Text>
            <Text font="Space Mono" size={8.5} weight="bold" color="#E6C96E">ES-01</Text>
          </Frame>
        </Frame>

        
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

          
          <Frame w="fill" flex="col" items="center" gap={4}>
            <Frame name="Barcode" w={234} h={34} overflow="hidden"><Frame position="absolute" x={0} y={0} w={5.7} h={34} bg="#1A1B18" /><Frame position="absolute" x={11.8} y={0} w={3.8} h={34} bg="#1A1B18" /><Frame position="absolute" x={23.6} y={0} w={1.9} h={34} bg="#1A1B18" /><Frame position="absolute" x={27.6} y={0} w={7.6} h={34} bg="#1A1B18" /><Frame position="absolute" x={37.3} y={0} w={1.9} h={34} bg="#1A1B18" /><Frame position="absolute" x={47.2} y={0} w={5.7} h={34} bg="#1A1B18" /><Frame position="absolute" x={59} y={0} w={1.9} h={34} bg="#1A1B18" /><Frame position="absolute" x={70.8} y={0} w={3.8} h={34} bg="#1A1B18" /><Frame position="absolute" x={80.7} y={0} w={7.6} h={34} bg="#1A1B18" /><Frame position="absolute" x={90.4} y={0} w={3.8} h={34} bg="#1A1B18" /><Frame position="absolute" x={96.3} y={0} w={1.9} h={34} bg="#1A1B18" /><Frame position="absolute" x={104.3} y={0} w={5.7} h={34} bg="#1A1B18" /><Frame position="absolute" x={118} y={0} w={1.9} h={34} bg="#1A1B18" /><Frame position="absolute" x={129.9} y={0} w={1.9} h={34} bg="#1A1B18" /><Frame position="absolute" x={139.8} y={0} w={7.6} h={34} bg="#1A1B18" /><Frame position="absolute" x={149.5} y={0} w={1.9} h={34} bg="#1A1B18" /><Frame position="absolute" x={153.5} y={0} w={3.8} h={34} bg="#1A1B18" /><Frame position="absolute" x={163.4} y={0} w={5.7} h={34} bg="#1A1B18" /><Frame position="absolute" x={177.1} y={0} w={3.8} h={34} bg="#1A1B18" /><Frame position="absolute" x={187} y={0} w={1.9} h={34} bg="#1A1B18" /><Frame position="absolute" x={200.7} y={0} w={3.8} h={34} bg="#1A1B18" /><Frame position="absolute" x={206.6} y={0} w={1.9} h={34} bg="#1A1B18" /><Frame position="absolute" x={210.6} y={0} w={5.7} h={34} bg="#1A1B18" /><Frame position="absolute" x={222.4} y={0} w={3.8} h={34} bg="#1A1B18" /></Frame>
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
          <Frame name="Acoustic Grill 02" flex="col" gap={6} rotate={-28}>
      <Frame name="Grill Slot 1" w={72} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={72} h={4} bg="#262822" rounded={2} />
      </Frame>
      <Frame name="Grill Slot 2" w={72} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={72} h={4} bg="#262822" rounded={2} />
      </Frame>
      <Frame name="Grill Slot 3" w={72} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={72} h={4} bg="#262822" rounded={2} />
      </Frame>
      <Frame name="Grill Slot 4" w={72} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={72} h={4} bg="#262822" rounded={2} />
      </Frame>
      <Frame name="Grill Slot 5" w={72} h={6} rounded={3} bg="#BDB6A0" overflow="hidden">
        <Frame position="absolute" x={0} y={0} w={72} h={4} bg="#262822" rounded={2} />
      </Frame></Frame>
        </Frame>
        <Frame w="fill" flex="row" justify="between" items="center" px={4}>
          <Text font="Space Mono" size={8} color="#4A463A">MODEL ANT-89-ES</Text>
          <Text font="Space Mono" size={8} weight="bold" color="#1E5C38">ACTIVE</Text>
        </Frame>
      </Frame>
    </Frame>

    
    <Frame name="Right Output Bay" grow={1} h="fill" flex="col" gap={14}>
      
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
          
          <Frame name="Power LED Strip 02" w={36} h="fill" flex="col" justify="center" items="center" gap={6}>
            <Frame name="LED Ring LIT" w={16} h={16} rounded={8} bg="#122B1B" stroke="#6E7566" strokeWidth={1.5} flex="row" justify="center" items="center">
              <Frame w={10} h={10} rounded={5} bg="#4BD17E">
                <Frame position="absolute" x={2} y={2} w={3} h={3} rounded={1.5} bg="#E6FFEE" />
              </Frame>
            </Frame>
            <Text font="Space Mono" size={7.5} weight="bold" color="#A6F22E">PWR</Text>
            <Text font="Space Mono" size={7} color="#8CC234">LOCK</Text>
          </Frame>

          
          <Frame name="CRT Screen 02" w={514} h={272} rounded={5} bg="#111711" stroke="#080B08" strokeWidth={2} flex="col" overflow="hidden" shadow="inset 0 3 10 #040604">
            <Frame name="CRT Header Bar 02" w="fill" h={28} bg="#A6F22E" px={12} flex="row" justify="between" items="center">
              <Text font="Silkscreen" size={10} color="#111711">FLASH COMPLETE</Text>
              <Text font="Space Mono" size={9.5} weight="bold" color="#111711">SHA256 OK  ·  14ms</Text>
            </Frame>

            <Frame name="CRT Content 02" w="fill" grow={1} px={16} py={12} flex="col" justify="between">
              
              <Frame name="Block Progress Section" w="fill" flex="col" gap={6}>
                <Frame w="fill" flex="row" justify="between" items="center">
                  <Text font="Space Mono" size={9.5} color="#8CC234">WRITE &amp; VERIFY MATRIX</Text>
                  <Text font="Silkscreen" size={10} color="#A6F22E">100% VERIFIED</Text>
                </Frame>
                <Frame w="fill" rounded={3} bg="#0C110C" stroke="#364C23" strokeWidth={1} px={8} py={7} flex="row" justify="center" items="center">
                  <Frame name="Progress Matrix" flex="row" gap={3} items="center"><Frame name="Block 1" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 2" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 3" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 4" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 5" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 6" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 7" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 8" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 9" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 10" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 11" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 12" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 13" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 14" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 15" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 16" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 17" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 18" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 19" w={20} h={16} rounded={1} bg="#A6F22E" /><Frame name="Block 20" w={20} h={16} rounded={1} bg="#A6F22E" /></Frame>
                </Frame>
              </Frame>

              
              <Frame name="Verification Log" w="fill" flex="col" gap={3}>
                
    <Frame name="Log ROM CHECKSUM" w="fill" h={21} flex="row" items="center" gap={8}>
      <Text font="Space Mono" size={10.5} weight="bold" color="#4BD17E" w={38}>[OK]</Text>
      <Text font="Space Mono" size={10.5} color="#A6F22E" w={128}>ROM CHECKSUM</Text>
      <Text font="Space Mono" size={10.5} color="#DCE8C8" grow={1}>SHA256 MATCH · 6.0 MB</Text>
    </Frame>
                
    <Frame name="Log TOKEN ISSUED" w="fill" h={21} flex="row" items="center" gap={8}>
      <Text font="Space Mono" size={10.5} weight="bold" color="#4BD17E" w={38}>[OK]</Text>
      <Text font="Space Mono" size={10.5} color="#A6F22E" w={128}>TOKEN ISSUED</Text>
      <Text font="Space Mono" size={10.5} color="#DCE8C8" grow={1}>64-HEX KEYCARD STAMPED</Text>
    </Frame>
                
    <Frame name="Log ACL LOCKDOWN" w="fill" h={21} flex="row" items="center" gap={8}>
      <Text font="Space Mono" size={10.5} weight="bold" color="#4BD17E" w={38}>[OK]</Text>
      <Text font="Space Mono" size={10.5} color="#A6F22E" w={128}>ACL LOCKDOWN</Text>
      <Text font="Space Mono" size={10.5} color="#DCE8C8" grow={1}>owner@company.com</Text>
    </Frame>
                
    <Frame name="Log TAILSCALE TLS" w="fill" h={21} flex="row" items="center" gap={8}>
      <Text font="Space Mono" size={10.5} weight="bold" color="#4BD17E" w={38}>[OK]</Text>
      <Text font="Space Mono" size={10.5} color="#A6F22E" w={128}>TAILSCALE TLS</Text>
      <Text font="Space Mono" size={10.5} color="#DCE8C8" grow={1}>https://spain-1.ts.net</Text>
    </Frame>
                
    <Frame name="Log WIN SERVICE" w="fill" h={21} flex="row" items="center" gap={8}>
      <Text font="Space Mono" size={10.5} weight="bold" color="#4BD17E" w={38}>[OK]</Text>
      <Text font="Space Mono" size={10.5} color="#A6F22E" w={128}>WIN SERVICE</Text>
      <Text font="Space Mono" size={10.5} color="#DCE8C8" grow={1}>BOOT: AUTO-RUN</Text>
    </Frame>
                
    <Frame name="Log HEALTHZ 200" w="fill" h={21} flex="row" items="center" gap={8}>
      <Text font="Space Mono" size={10.5} weight="bold" color="#4BD17E" w={38}>[OK]</Text>
      <Text font="Space Mono" size={10.5} color="#A6F22E" w={128}>HEALTHZ 200</Text>
      <Text font="Space Mono" size={10.5} color="#A6F22E" grow={1}>14ms · 30 TOOLS ARMED</Text>
    </Frame>
              </Frame>

              <Frame w="fill" flex="col" gap={5}>
                <Frame w="fill" h={1} bg="#2F4221" />
                <Text font="Space Mono" size={10} weight="bold" color="#A6F22E">&gt; UNIT spain-1 ONLINE · KEYCARD EJECTED · COPY BELOW</Text>
              </Frame>
            </Frame>

            <Frame name="CRT Scanlines" position="absolute" x={0} y={0} w={514} h={272} overflow="hidden"><Frame position="absolute" x={0} y={4} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={10} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={16} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={22} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={28} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={34} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={40} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={46} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={52} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={58} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={64} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={70} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={76} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={82} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={88} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={94} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={100} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={106} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={112} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={118} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={124} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={130} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={136} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={142} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={148} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={154} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={160} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={166} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={172} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={178} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={184} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={190} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={196} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={202} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={208} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={214} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={220} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={226} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={232} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={238} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={244} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={250} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={256} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={262} w={514} h={1} bg="#000000" opacity={0.14} /><Frame position="absolute" x={0} y={268} w={514} h={1} bg="#000000" opacity={0.14} /></Frame>
          </Frame>
        </Frame>
      </Frame>

      
      <Frame name="Control Deck 02" w="fill" grow={1} rounded={8} bg="#D8D1BC" stroke="#A69F88" strokeWidth={1.5} p={14} flex="col" justify="between" shadow="inset 0 2 0 #B8B09A">
        
        <Frame name="Locked DIP Strip" w="fill" h={38} rounded={5} bg="#CFC8B3" stroke="#9B937C" strokeWidth={1} px={10} flex="row" justify="between" items="center">
          <Frame flex="row" items="center" gap={6}>
            <Text font="Silkscreen" size={8.5} color="#1A1B18">DIP</Text>
            <Frame px={6} py={3} rounded={2} bg="#1E5C38"><Text font="Space Mono" size={8} weight="bold" color="#FFFFFF">1:SLEEP ON</Text></Frame>
            <Frame px={6} py={3} rounded={2} bg="#40423B"><Text font="Space Mono" size={8} color="#F2EDE0">2:ARB OFF</Text></Frame>
            <Frame px={6} py={3} rounded={2} bg="#40423B"><Text font="Space Mono" size={8} color="#F2EDE0">3:ADM OFF</Text></Frame>
            <Frame px={6} py={3} rounded={2} bg="#40423B"><Text font="Space Mono" size={8} color="#F2EDE0">4:TAG OFF</Text></Frame>
          </Frame>
          <Frame flex="row" items="center" gap={5}>
            <Vector w={10} h={11} d="M2 5 L2 3.2 C2 1.8 3.2 0.8 5 0.8 C6.8 0.8 8 1.8 8 3.2 L8 5 M1.5 5 L8.5 5 L8.5 10 L1.5 10 Z" stroke="#1E5C38" strokeWidth={1.3} />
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
  
    <Frame name="Screw BL 02" position="absolute" x={10} y={600} w={14} h={14} rounded={7} bg="#C7C0AA" stroke="#8C8570" strokeWidth={1}>
      <Frame position="absolute" x={2} y={2} w={10} h={10} rounded={5} bg="#B5AE97" />
      <Frame position="absolute" x={3} y={6} w={8} h={2} bg="#635E4F" />
      <Frame position="absolute" x={6} y={3} w={2} h={8} bg="#635E4F" />
    </Frame>
  
    <Frame name="Screw BR 02" position="absolute" x={896} y={600} w={14} h={14} rounded={7} bg="#C7C0AA" stroke="#8C8570" strokeWidth={1}>
      <Frame position="absolute" x={2} y={2} w={10} h={10} rounded={5} bg="#B5AE97" />
      <Frame position="absolute" x={3} y={6} w={8} h={2} bg="#635E4F" />
      <Frame position="absolute" x={6} y={3} w={2} h={8} bg="#635E4F" />
    </Frame>
</Frame>
  </Frame>

  
  <Frame name="Concept Footer" w="fill" h={16} flex="row" justify="between" items="center">
    <Text font="Space Mono" size={8.5} color="#A6A08E">PALETTE: ABS-PUTTY #E9E4D3  ·  BEVEL #D8D1BC  ·  CRT #111711  ·  PHOSPHOR #A6F22E  ·  TACTILE-RED #C92E23  ·  CARBON #1A1B18</Text>
    <Text font="Space Mono" size={8.5} color="#A6A08E">ANTICO-SETUP.EXE  ·  1920×700  ·  PAIR A-01 / A-02</Text>
  </Frame>
</Frame>