<Frame name="ConceptC_Press_Showcase" w={1920} h={700} bg="#D8D0C1" overflow="hidden">
  
  <Line name="MatTopRule" x={28} y={31} w={1864} h={0} stroke="#C2B9A8" strokeWidth={1} />
  <Line name="MatBotRule" x={28} y={669} w={1864} h={0} stroke="#C2B9A8" strokeWidth={1} />

  
  <Frame name="CaptionLeft" position="absolute" x={28} y={10} w={920} h={18} flex="row" justify="between" items="center" pr={12}>
    <Text font="Space Mono" size={10} weight="bold" color="#111111" letterSpacing={0.9}>PRESS // 01 — DRAFTING THE PASS</Text>
    <Text font="Space Mono" size={9.5} color="#555049" letterSpacing={0.5}>FORM AT-01 · 2-INK RISO</Text>
  </Frame>
  <Frame name="CaptionRight" position="absolute" x={972} y={10} w={920} h={18} flex="row" justify="between" items="center">
    <Text font="Space Mono" size={10} weight="bold" color="#111111" letterSpacing={0.9}>PRESS // 02 — COMMISSIONED</Text>
    <Text font="Space Mono" size={9.5} color="#555049" letterSpacing={0.6}>PERFORATION SEPARATED  ·  STAMPED SPAIN-1</Text>
  </Frame>

  
  <Line name="S1CropTLH" x={10} y={40} w={12} h={0} stroke="#6B645A" strokeWidth={1} />
    <Line name="S1CropTLV" x={28} y={22} w={0} h={12} stroke="#6B645A" strokeWidth={1} />
    <Line name="S1CropTRH" x={954} y={40} w={12} h={0} stroke="#6B645A" strokeWidth={1} />
    <Line name="S1CropTRV" x={948} y={22} w={0} h={12} stroke="#6B645A" strokeWidth={1} />
    <Line name="S1CropBLH" x={10} y={660} w={12} h={0} stroke="#6B645A" strokeWidth={1} />
    <Line name="S1CropBLV" x={28} y={666} w={0} h={12} stroke="#6B645A" strokeWidth={1} />
    <Line name="S1CropBRH" x={954} y={660} w={12} h={0} stroke="#6B645A" strokeWidth={1} />
    <Line name="S1CropBRV" x={948} y={666} w={0} h={12} stroke="#6B645A" strokeWidth={1} />
  <Line name="S2CropTLH" x={954} y={40} w={12} h={0} stroke="#6B645A" strokeWidth={1} />
    <Line name="S2CropTLV" x={972} y={22} w={0} h={12} stroke="#6B645A" strokeWidth={1} />
    <Line name="S2CropTRH" x={1628} y={40} w={12} h={0} stroke="#6B645A" strokeWidth={1} />
    <Line name="S2CropTRV" x={1622} y={22} w={0} h={12} stroke="#6B645A" strokeWidth={1} />
    <Line name="S2CropBLH" x={954} y={660} w={12} h={0} stroke="#6B645A" strokeWidth={1} />
    <Line name="S2CropBLV" x={972} y={666} w={0} h={12} stroke="#6B645A" strokeWidth={1} />
    <Line name="S2CropBRH" x={1628} y={660} w={12} h={0} stroke="#6B645A" strokeWidth={1} />
    <Line name="S2CropBRV" x={1622} y={666} w={0} h={12} stroke="#6B645A" strokeWidth={1} />

  
  <Rectangle name="S1Shadow" position="absolute" x={35} y={47} w={920} h={620} bg="#B8B0A1" />
  <Rectangle name="S2MainShadow" position="absolute" x={979} y={47} w={650} h={620} bg="#B8B0A1" />

  
  
  
  <Frame name="Screen01_DraftingPass" position="absolute" x={28} y={40} w={920} h={620} bg="#F6F1E7" stroke="#111111" strokeWidth={1.5} overflow="hidden">

    
    <Frame name="S1MainBody" position="absolute" x={0} y={0} w={670} h={620} bg="#F6F1E7" overflow="hidden">

      
      <Frame name="S1TopBand" position="absolute" x={0} y={0} w={670} h={36} bg="#1638A6" flex="row" justify="between" items="center" px={22}>
        <Text font="Space Mono" size={10.5} weight="bold" color="#F6F1E7" letterSpacing={1.4}>EXPRESS COMMISSIONING PASS</Text>
        <Text font="Space Mono" size={9.5} color="#DCE2F2" letterSpacing={0.8} fontFeatures={{ tnum: true }}>SERIES IV  ·  NO. 00419  ·  2026-12-28</Text>
      </Frame>

      
      <Frame name="S1Masthead" position="absolute" x={0} y={36} w={670} h={140} bg="#F6F1E7" overflow="hidden" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 2, left: 0 }}>
        
        <Text name="S1BledIndex" position="absolute" x={452} y={-28} font="Bricolage Grotesque" size={198} weight="bold" color="#1638A6" lineHeight="86%" letterSpacing={-10}>01</Text>
        
        <Frame name="S1MastReg" position="absolute" x={16.5} y={12.5} w={11} h={11}><Ellipse name="S1MastRegRing" x={1.8} y={1.8} w={7.5} h={7.5} stroke="#1638A6" strokeWidth={0.9} /><Line name="S1MastRegH" x={0} y={5.5} w={11} h={0} stroke="#1638A6" strokeWidth={0.9} /><Line name="S1MastRegV" x={5.5} y={0} w={0} h={11} stroke="#1638A6" strokeWidth={0.9} /></Frame>
        
        <Text name="S1Wordmark" position="absolute" x={26} y={18} font="Bricolage Grotesque" size={72} weight="bold" color="#111111" lineHeight="90%" letterSpacing={-3.4}>antico</Text>
        
        <Ellipse name="S1WordDot" position="absolute" x={234} y={69} w={14} h={14} bg="#E8432E" />
        
        <Text name="S1Sub1" position="absolute" x={28} y={95} font="Space Mono" size={10.5} weight="bold" color="#111111" letterSpacing={1.1}>WINDOWS HOST COMMISSIONING MANIFEST</Text>
        <Text name="S1Sub2" position="absolute" x={28} y={113} font="Space Mono" size={9.5} color="#555049" letterSpacing={0.5}>CLASS: DESKTOP DAEMON  ·  30 TOOLS ARMED  ·  EDITION 0.1</Text>

        
        <Frame name="S1PriorityBox" position="absolute" x={330} y={36} w={96} h={48} bg="#F6F1E7" stroke="#BD2B19" strokeWidth={2} flex="col" justify="center" items="center" gap={1}>
          <Text font="Space Mono" size={8.5} weight="bold" color="#BD2B19" letterSpacing={1.5}>PRIORITY</Text>
          <Text font="Space Grotesk" size={15} weight="bold" color="#111111" letterSpacing={1.0}>LOCAL</Text>
        </Frame>
      </Frame>

      
      <Frame name="S1RouteStrip" position="absolute" x={0} y={176} w={670} h={108} flex="row" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1.5, left: 0 }}>
        <Frame name="S1Origin" w={194} h={108} flex="col" justify="center" pl={24} gap={3}>
          <Text font="Space Mono" size={9} weight="bold" color="#555049" letterSpacing={1.2}>FROM · ORIGIN</Text>
          <Text font="Space Grotesk" size={32} weight="bold" color="#1638A6" letterSpacing={-0.8}>MAC-HUB</Text>
          <Text font="Space Mono" size={8.5} color="#555049" letterSpacing={0.6}>ARM64 · OPERATOR</Text>
        </Frame>

        <Frame name="S1ArrowBox" w={116} h={108} flex="col" justify="center" items="center" gap={5}>
          <Text font="Space Mono" size={8} weight="bold" color="#BD2B19" letterSpacing={0.8}>TLS 1.3 · DIRECT</Text>
          <Frame name="S1RouteArrow" w={86} h={18}>
            <Line name="S1ArrShaft" position="absolute" x={0} y={9} w={78} h={0} stroke="#111111" strokeWidth={2} />
            <Vector name="S1ArrHead" position="absolute" x={72} y={3} w={12} h={12} d="M0 0 L12 6 L0 12 Z" bg="#E8432E" />
            <Ellipse name="S1ArrOrigin" position="absolute" x={0} y={5.5} w={7} h={7} bg="#1638A6" />
          </Frame>
          <Text font="Space Mono" size={8} color="#555049" letterSpacing={0.6}>TAILSCALE MESH</Text>
        </Frame>

        <Frame name="S1Dest" w={214} h={108} flex="col" justify="center" pl={16} gap={3} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
          <Text font="Space Mono" size={9} weight="bold" color="#555049" letterSpacing={1.2}>TO · DESTINATION</Text>
          <Text font="Space Grotesk" size={32} weight="bold" color="#111111" letterSpacing={-0.8}>SPAIN-1</Text>
          <Text font="Space Mono" size={8.5} color="#555049" letterSpacing={0.6}>WIN-GPU · AMD64</Text>
        </Frame>

        <Frame name="S1Gate" w={146} h={108} bg="#ECE5D6" flex="col" justify="center" items="center" gap={2}>
          <Text font="Space Mono" size={8.5} weight="bold" color="#555049" letterSpacing={1.2}>BERTH / PORT</Text>
          <Text font="Space Mono" size={32} weight="bold" color="#E8432E" letterSpacing={-0.5} fontFeatures={{ tnum: true }}>8765</Text>
          <Text font="Space Mono" size={8} weight="bold" color="#111111" letterSpacing={0.8}>LOOPBACK ONLY</Text>
        </Frame>
      </Frame>

      
      <Frame name="S1ManifestRow1" position="absolute" x={0} y={284} w={670} h={74} flex="row" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
        <Frame name="S1CellPassenger" w={335} h={74} flex="col" justify="center" pl={24} pr={16} gap={2} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
          <Text font="Space Mono" size={8.5} weight="bold" color="#555049" letterSpacing={1.2}>PASSENGER / PRINCIPAL</Text>
          <Text font="Space Mono" size={15.5} weight="bold" color="#111111">owner@company.com</Text>
          <Text font="Space Mono" size={8.5} color="#555049">AUTHENTICATED OWNER · NO GUEST ACCESS</Text>
        </Frame>
        <Frame name="S1CellCargo" w={335} h={74} flex="col" justify="center" pl={20} pr={16} gap={2}>
          <Text font="Space Mono" size={8.5} weight="bold" color="#555049" letterSpacing={1.2}>CARGO / WORKSPACE ROOTS</Text>
          <Text font="Space Mono" size={15.5} weight="bold" color="#111111">C:\work · exports</Text>
          <Text font="Space Mono" size={8.5} color="#555049">SCOPED R/W ROOT · JAILED TRAVERSAL</Text>
        </Frame>
      </Frame>

      <Frame name="S1ManifestRow2" position="absolute" x={0} y={358} w={670} h={74} flex="row" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
        <Frame name="S1CellBerth" w={335} h={74} flex="col" justify="center" pl={24} pr={16} gap={2} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
          <Text font="Space Mono" size={8.5} weight="bold" color="#555049" letterSpacing={1.2}>BERTH / BIND ADDRESS</Text>
          <Text font="Space Mono" size={15.5} weight="bold" color="#1638A6" fontFeatures={{ tnum: true }}>127.0.0.1:8765</Text>
          <Text font="Space Mono" size={8.5} color="#555049">HTTPS LOCAL · ZERO WAN EXPOSURE</Text>
        </Frame>
        <Frame name="S1CellPower" w={335} h={74} flex="col" justify="center" pl={20} pr={16} gap={2}>
          <Text font="Space Mono" size={8.5} weight="bold" color="#555049" letterSpacing={1.2}>POWER / THERMAL LOCK</Text>
          <Frame flex="row" items="center" gap={8}>
            <Rectangle name="PowerDot" w={9} h={9} bg="#E8432E" />
            <Text font="Space Mono" size={15.5} weight="bold" color="#BD2B19">AC LOCKED</Text>
          </Frame>
          <Text font="Space Mono" size={8.5} color="#555049">PERFBOOST 0x0 · 3.1 GHZ NOMINAL</Text>
        </Frame>
      </Frame>

      
      <Frame name="S1DispatchBand" position="absolute" x={0} y={432} w={670} h={44} bg="#DCE2F2" flex="row" justify="between" items="center" px={24} stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1.5, left: 0 }}>
        <Text font="Space Mono" size={9.5} weight="bold" color="#1638A6" letterSpacing={0.9}>MANIFEST NOTE</Text>
        <Text font="Space Mono" size={9.5} color="#111111" letterSpacing={0.3} fontFeatures={{ tnum: true }}>antico.exe (6.02 MiB · CRT-STATIC)  ·  SHA-256 ON SEAT  ·  MESH 100.64.0.10</Text>
      </Frame>

      
      <Frame name="S1ProofStrip" position="absolute" x={0} y={476} w={670} h={112} flex="row" items="center">
        <Frame name="S1BarcodeBlock" w={388} h={112} flex="col" justify="center" pl={24} gap={7} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
          <Frame name="S1Barcode" w={280} h={44}>
            <Rectangle name="Bar0" x={0.0} y={0.0} w={4} h={44} bg="#111111" />
        <Rectangle name="Bar2" x={6.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar4" x={11.0} y={0.0} w={6} h={44} bg="#111111" />
        <Rectangle name="Bar6" x={19.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar8" x={25.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar10" x={29.0} y={0.0} w={5} h={44} bg="#111111" />
        <Rectangle name="Bar12" x={37.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar14" x={41.0} y={0.0} w={4} h={44} bg="#111111" />
        <Rectangle name="Bar16" x={47.0} y={0.0} w={3} h={44} bg="#111111" />
        <Rectangle name="Bar18" x={52.0} y={0.0} w={6} h={44} bg="#111111" />
        <Rectangle name="Bar20" x={60.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar22" x={65.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar24" x={71.0} y={0.0} w={5} h={44} bg="#111111" />
        <Rectangle name="Bar26" x={78.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar28" x={82.0} y={0.0} w={3} h={44} bg="#111111" />
        <Rectangle name="Bar30" x={89.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar32" x={93.0} y={0.0} w={6} h={44} bg="#111111" />
        <Rectangle name="Bar34" x={101.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar36" x={106.0} y={0.0} w={4} h={44} bg="#111111" />
        <Rectangle name="Bar38" x={112.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar40" x={116.0} y={0.0} w={5} h={44} bg="#111111" />
        <Rectangle name="Bar42" x={123.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar44" x={129.0} y={0.0} w={3} h={44} bg="#111111" />
        <Rectangle name="Bar46" x={134.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar48" x={138.0} y={0.0} w={4} h={44} bg="#111111" />
        <Rectangle name="Bar50" x={144.0} y={0.0} w={6} h={44} bg="#111111" />
        <Rectangle name="Bar52" x={152.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar54" x={157.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar56" x={161.0} y={0.0} w={4} h={44} bg="#111111" />
        <Rectangle name="Bar58" x={167.0} y={0.0} w={3} h={44} bg="#111111" />
        <Rectangle name="Bar60" x={172.0} y={0.0} w={5} h={44} bg="#111111" />
        <Rectangle name="Bar62" x={179.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar64" x={184.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar66" x={190.0} y={0.0} w={2} h={44} bg="#111111" />
        <Rectangle name="Bar68" x={194.0} y={0.0} w={6} h={44} bg="#111111" />
          </Frame>
          <Text font="Space Mono" size={10} weight="bold" color="#111111" letterSpacing={2.0} fontFeatures={{ tnum: true }}>AT-2026-S1-9F4C-A81E-01</Text>
          <Text font="Space Mono" size={8} color="#555049" letterSpacing={0.9}>FORM AT-01  ·  PRESENT AT COMMISSIONING GATE  ·  DO NOT FOLD</Text>
        </Frame>

        <Frame name="S1InkProof" w={282} h={112} flex="col" justify="center" pl={22} pr={18} gap={8}>
          <Frame flex="row" justify="between" items="center" w={240}>
            <Text font="Space Mono" size={8.5} weight="bold" color="#111111" letterSpacing={1.1}>2-INK RISO PROOF</Text>
            <Frame name="S1ProofReg" position="absolute" x={225.5} y={0.5} w={13} h={13}><Ellipse name="S1ProofRegRing" x={2.1} y={2.1} w={8.8} h={8.8} stroke="#111111" strokeWidth={0.9} /><Line name="S1ProofRegH" x={0} y={6.5} w={13} h={0} stroke="#111111" strokeWidth={0.9} /><Line name="S1ProofRegV" x={6.5} y={0} w={0} h={13} stroke="#111111" strokeWidth={0.9} /></Frame>
          </Frame>
          <Frame flex="row" gap={6} items="center">
            <Frame flex="col" items="center" gap={3}>
              <Rectangle name="SwCobalt" w={48} h={22} bg="#1638A6" stroke="#111111" strokeWidth={0.8} />
              <Text font="Space Mono" size={7.5} color="#555049">COBALT</Text>
            </Frame>
            <Frame flex="col" items="center" gap={3}>
              <Rectangle name="SwCoral" w={48} h={22} bg="#E8432E" stroke="#111111" strokeWidth={0.8} />
              <Text font="Space Mono" size={7.5} color="#555049">CORAL</Text>
            </Frame>
            <Frame flex="col" items="center" gap={3}>
              <Rectangle name="SwOver" w={48} h={22} bg="#4B1E46" stroke="#111111" strokeWidth={0.8} />
              <Text font="Space Mono" size={7.5} color="#555049">OVERPRT</Text>
            </Frame>
            <Frame flex="col" items="center" gap={3}>
              <Rectangle name="SwKey" w={48} h={22} bg="#111111" />
              <Text font="Space Mono" size={7.5} color="#555049">KEY K</Text>
            </Frame>
          </Frame>
          <Text font="Space Mono" size={8} color="#555049" letterSpacing={0.5}>REG ±0.5MM  ·  240GSM NEWSPRINT</Text>
        </Frame>
      </Frame>

      
      <Frame name="S1BotBar" position="absolute" x={0} y={588} w={670} h={32} bg="#111111" flex="row" justify="between" items="center" px={24}>
        <Text font="Space Mono" size={8.5} color="#F6F1E7" letterSpacing={1.0}>ANTICO TRANSIT PRESS</Text>
        <Text font="Space Mono" size={8.5} color="#C8C1B4" letterSpacing={0.8}>VALID FOR ONE LOCAL COMMISSIONING</Text>
        <Text font="Space Mono" size={8.5} weight="bold" color="#E8432E" letterSpacing={0.8}>SEQ 00419 / A</Text>
      </Frame>
    </Frame>

    
    <Frame name="S1ControlStub" position="absolute" x={670} y={0} w={250} h={620} bg="#ECE5D6" overflow="hidden">
      
      <Frame name="S1StubTop" position="absolute" x={0} y={0} w={250} h={36} bg="#BD2B19" flex="row" justify="center" items="center">
        <Text font="Space Mono" size={9.5} weight="bold" color="#F6F1E7" letterSpacing={1.2}>CONTROL STUB · RETAIN</Text>
      </Frame>

      
      <Frame name="S1StubHead" position="absolute" x={0} y={36} w={250} h={68} flex="col" justify="center" px={20} gap={3} stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1.5, left: 0 }}>
        <Frame flex="row" justify="between" items="center" w={210}>
          <Text font="Space Grotesk" size={15} weight="bold" color="#111111" letterSpacing={0.4}>FORM AT-01 / B</Text>
          <Rectangle name="StubTagDot" w={10} h={10} bg="#1638A6" />
        </Frame>
        <Text font="Space Mono" size={8.5} color="#555049" letterSpacing={0.6}>DETACH UPON COMMISSION</Text>
      </Frame>

      
      <Frame name="S1StubRows" position="absolute" x={0} y={104} w={250} h={195} flex="col">
        <Frame name="StR1" w={250} h={39} flex="row" justify="between" items="center" px={20} stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
          <Text font="Space Mono" size={8.5} color="#555049">DEST</Text>
          <Text font="Space Mono" size={11} weight="bold" color="#111111">SPAIN-1</Text>
        </Frame>
        <Frame name="StR2" w={250} h={39} flex="row" justify="between" items="center" px={20} stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
          <Text font="Space Mono" size={8.5} color="#555049">BERTH</Text>
          <Text font="Space Mono" size={10.5} weight="bold" color="#1638A6" fontFeatures={{ tnum: true }}>127.0.0.1:8765</Text>
        </Frame>
        <Frame name="StR3" w={250} h={39} flex="row" justify="between" items="center" px={20} stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
          <Text font="Space Mono" size={8.5} color="#555049">TOOLS</Text>
          <Text font="Space Mono" size={11} weight="bold" color="#111111">30 ARMED</Text>
        </Frame>
        <Frame name="StR4" w={250} h={39} flex="row" justify="between" items="center" px={20} stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
          <Text font="Space Mono" size={8.5} color="#555049">PAYLOAD</Text>
          <Text font="Space Mono" size={11} weight="bold" color="#111111" fontFeatures={{ tnum: true }}>6.02 MiB</Text>
        </Frame>
        <Frame name="StR5" w={250} h={39} flex="row" justify="between" items="center" px={20} bg="#F9DDD8" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1.5, left: 0 }}>
          <Text font="Space Mono" size={8.5} weight="bold" color="#111111">STATE</Text>
          <Text font="Space Mono" size={9.5} weight="bold" color="#BD2B19" letterSpacing={0.4}>AWAITING PUNCH</Text>
        </Frame>
      </Frame>

      
      <Frame name="S1PunchZone" position="absolute" x={0} y={299} w={250} h={114} flex="col" justify="center" items="center" gap={6}>
        <Frame name="S1PunchTarget" w={74} h={74} rounded={37} bg="#F6F1E7" stroke="#1638A6" strokeWidth={1.8} strokeDash="5 4" flex="col" justify="center" items="center" gap={1}>
          <Text font="Space Mono" size={9.5} weight="bold" color="#1638A6" letterSpacing={1.0}>PUNCH</Text>
          <Text font="Space Mono" size={8.5} color="#1638A6" letterSpacing={0.8}>TARGET</Text>
        </Frame>
        <Text font="Space Mono" size={7.5} color="#555049" letterSpacing={0.9}>STAMP SEALS &amp; DETACHES STUB</Text>
      </Frame>

      
      <Rectangle name="S1BtnShadow" position="absolute" x={27} y={425} w={204} h={58} bg="#111111" />
      <Frame name="S1ProvisionBtn" position="absolute" x={22} y={420} w={204} h={58} bg="#BD2B19" stroke="#111111" strokeWidth={2} flex="row" justify="center" items="center" gap={10}>
        <Text name="S1ProvisionLabel" font="Bricolage Grotesque" size={22} weight="bold" color="#F6F1E7" letterSpacing={1.2}>PROVISION</Text>
        <Vector name="BtnArrow" w={11} h={13} d="M0 0 L11 6.5 L0 13 Z" bg="#F6F1E7" />
      </Frame>
      <Text name="S1BtnHint" position="absolute" x={20} y={492} w={210} font="Space Mono" size={8.5} color="#555049" textAlign="center" letterSpacing={0.7}>CLICK OR PRESS [ENTER]</Text>

      
      <Frame name="S1StubBarcode" position="absolute" x={22} y={524} w={206} h={52} flex="col" items="center" gap={5}>
        <Frame name="S1StubBars" w={180} h={28}>
          <Rectangle name="Bar0" x={0.0} y={0.0} w={3} h={28} bg="#111111" />
        <Rectangle name="Bar2" x={5.0} y={0.0} w={2} h={28} bg="#111111" />
        <Rectangle name="Bar4" x={9.0} y={0.0} w={5} h={28} bg="#111111" />
        <Rectangle name="Bar6" x={16.0} y={0.0} w={2} h={28} bg="#111111" />
        <Rectangle name="Bar8" x={21.0} y={0.0} w={4} h={28} bg="#111111" />
        <Rectangle name="Bar10" x={27.0} y={0.0} w={2} h={28} bg="#111111" />
        <Rectangle name="Bar12" x={31.0} y={0.0} w={3} h={28} bg="#111111" />
        <Rectangle name="Bar14" x={37.0} y={0.0} w={6} h={28} bg="#111111" />
        <Rectangle name="Bar16" x={45.0} y={0.0} w={2} h={28} bg="#111111" />
        <Rectangle name="Bar18" x={49.0} y={0.0} w={4} h={28} bg="#111111" />
        <Rectangle name="Bar20" x={55.0} y={0.0} w={2} h={28} bg="#111111" />
        <Rectangle name="Bar22" x={60.0} y={0.0} w={5} h={28} bg="#111111" />
        <Rectangle name="Bar24" x={67.0} y={0.0} w={2} h={28} bg="#111111" />
        <Rectangle name="Bar26" x={71.0} y={0.0} w={3} h={28} bg="#111111" />
        <Rectangle name="Bar28" x={76.0} y={0.0} w={4} h={28} bg="#111111" />
        <Rectangle name="Bar30" x={82.0} y={0.0} w={2} h={28} bg="#111111" />
        <Rectangle name="Bar32" x={87.0} y={0.0} w={6} h={28} bg="#111111" />
        <Rectangle name="Bar34" x={95.0} y={0.0} w={2} h={28} bg="#111111" />
        <Rectangle name="Bar36" x={99.0} y={0.0} w={4} h={28} bg="#111111" />
        <Rectangle name="Bar38" x={105.0} y={0.0} w={3} h={28} bg="#111111" />
        <Rectangle name="Bar40" x={110.0} y={0.0} w={5} h={28} bg="#111111" />
        <Rectangle name="Bar42" x={117.0} y={0.0} w={2} h={28} bg="#111111" />
        <Rectangle name="Bar44" x={122.0} y={0.0} w={2} h={28} bg="#111111" />
        <Rectangle name="Bar46" x={126.0} y={0.0} w={4} h={28} bg="#111111" />
        </Frame>
        <Text font="Space Mono" size={8.5} weight="bold" color="#111111" letterSpacing={1.2} fontFeatures={{ tnum: true }}>№ 00419 · STUB B</Text>
      </Frame>

      
      <Frame name="S1StubBot" position="absolute" x={0} y={588} w={250} h={32} bg="#1638A6" flex="row" justify="center" items="center">
        <Text font="Space Mono" size={8.5} weight="bold" color="#F6F1E7" letterSpacing={1.2}>TEAR ALONG LINE</Text>
      </Frame>
    </Frame>

    
    <Rectangle name="S1Perf0" position="absolute" x={669.2} y={18.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf1" position="absolute" x={669.2} y={32.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf2" position="absolute" x={669.2} y={46.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf3" position="absolute" x={669.2} y={60.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf4" position="absolute" x={669.2} y={74.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf5" position="absolute" x={669.2} y={88.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf6" position="absolute" x={669.2} y={102.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf7" position="absolute" x={669.2} y={116.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf8" position="absolute" x={669.2} y={130.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf9" position="absolute" x={669.2} y={144.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf10" position="absolute" x={669.2} y={158.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf11" position="absolute" x={669.2} y={172.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf12" position="absolute" x={669.2} y={186.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf13" position="absolute" x={669.2} y={200.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf14" position="absolute" x={669.2} y={214.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf15" position="absolute" x={669.2} y={228.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf16" position="absolute" x={669.2} y={242.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf17" position="absolute" x={669.2} y={256.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf18" position="absolute" x={669.2} y={270.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf19" position="absolute" x={669.2} y={284.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf20" position="absolute" x={669.2} y={298.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf21" position="absolute" x={669.2} y={312.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf22" position="absolute" x={669.2} y={326.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf23" position="absolute" x={669.2} y={340.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf24" position="absolute" x={669.2} y={354.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf25" position="absolute" x={669.2} y={368.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf26" position="absolute" x={669.2} y={382.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf27" position="absolute" x={669.2} y={396.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf28" position="absolute" x={669.2} y={410.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf29" position="absolute" x={669.2} y={424.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf30" position="absolute" x={669.2} y={438.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf31" position="absolute" x={669.2} y={452.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf32" position="absolute" x={669.2} y={466.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf33" position="absolute" x={669.2} y={480.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf34" position="absolute" x={669.2} y={494.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf35" position="absolute" x={669.2} y={508.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf36" position="absolute" x={669.2} y={522.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf37" position="absolute" x={669.2} y={536.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf38" position="absolute" x={669.2} y={550.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf39" position="absolute" x={669.2} y={564.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf40" position="absolute" x={669.2} y={578.0} w={1.5} h={6.5} bg="#111111" />
      <Rectangle name="S1Perf41" position="absolute" x={669.2} y={592.0} w={1.5} h={6.5} bg="#111111" />
    <Ellipse name="S1NotchTop" position="absolute" x={659} y={-11} w={22} h={22} bg="#D8D0C1" stroke="#111111" strokeWidth={1.5} />
    <Ellipse name="S1NotchBot" position="absolute" x={659} y={609} w={22} h={22} bg="#D8D0C1" stroke="#111111" strokeWidth={1.5} />
    
    <Frame name="S1Scissors" position="absolute" x={660} y={54} w={20} h={22}>
      <Vector name="ScissorLeftLoop" position="absolute" x={2} y={1} w={7} h={7} d="M3.5 0.5 A3 3 0 1 1 3.49 0.5 Z" stroke="#E8432E" strokeWidth={1.4} />
        <Vector name="ScissorRightLoop" position="absolute" x={11} y={1} w={7} h={7} d="M3.5 0.5 A3 3 0 1 1 3.49 0.5 Z" stroke="#E8432E" strokeWidth={1.4} />
        <Vector name="ScissorBlade1" position="absolute" x={5} y={7} w={10} h={13} d="M0 0 L8.5 12" stroke="#111111" strokeWidth={1.4} strokeCap="round" />
        <Vector name="ScissorBlade2" position="absolute" x={5} y={7} w={10} h={13} d="M9.5 0 L1 12" stroke="#111111" strokeWidth={1.4} strokeCap="round" />
    </Frame>
  </Frame>

  
  
  
  <Frame name="Screen02_Commissioned" position="absolute" x={972} y={40} w={920} h={620} bg="#D8D0C1" overflow="visible">

    
    <Frame name="S2MainTicket" position="absolute" x={0} y={0} w={650} h={620} bg="#F6F1E7" stroke="#111111" strokeWidth={1.5} overflow="hidden">
      
      <Frame name="S2TopBand" position="absolute" x={0} y={0} w={650} h={36} bg="#1638A6" flex="row" justify="between" items="center" px={22}>
        <Text font="Space Mono" size={10.5} weight="bold" color="#F6F1E7" letterSpacing={1.4}>COMMISSIONING RECEIPT · VALIDATED</Text>
        <Text font="Space Mono" size={9.5} color="#DCE2F2" letterSpacing={0.7} fontFeatures={{ tnum: true }}>00:41:09 IST  ·  2026-12-28</Text>
      </Frame>

      
      <Frame name="S2Masthead" position="absolute" x={0} y={36} w={650} h={140} bg="#F6F1E7" overflow="hidden" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 2, left: 0 }}>
        
        <Text name="S2BledIndex" position="absolute" x={420} y={-28} font="Bricolage Grotesque" size={198} weight="bold" color="#1638A6" lineHeight="86%" letterSpacing={-10}>02</Text>
        <Frame name="S2MastReg" position="absolute" x={16.5} y={12.5} w={11} h={11}><Ellipse name="S2MastRegRing" x={1.8} y={1.8} w={7.5} h={7.5} stroke="#E8432E" strokeWidth={0.9} /><Line name="S2MastRegH" x={0} y={5.5} w={11} h={0} stroke="#E8432E" strokeWidth={0.9} /><Line name="S2MastRegV" x={5.5} y={0} w={0} h={11} stroke="#E8432E" strokeWidth={0.9} /></Frame>
        <Text name="S2Wordmark" position="absolute" x={26} y={18} font="Bricolage Grotesque" size={64} weight="bold" color="#111111" lineHeight="90%" letterSpacing={-3.0}>antico</Text>
        <Ellipse name="S2WordDot" position="absolute" x={210} y={64} w={12} h={12} bg="#1638A6" />
        
        <Frame name="S2ActiveTag" position="absolute" x={236} y={48} w={146} h={26} bg="#1638A6" flex="row" justify="center" items="center" gap={6}>
          <Ellipse name="S2LiveDot" w={7} h={7} bg="#F6F1E7" />
          <Text font="Space Mono" size={9.5} weight="bold" color="#F6F1E7" letterSpacing={0.9}>SPAIN-1 · ONLINE</Text>
        </Frame>
        <Text name="S2Sub1" position="absolute" x={28} y={92} font="Space Mono" size={10.5} weight="bold" color="#111111" letterSpacing={1.0}>TICKET PUNCHED  ·  6/6 CHECKS PASSED</Text>
        <Frame name="S2Sub2Row" position="absolute" x={28} y={110} w={390} h={16} flex="row" items="center" gap={6}>
          <Text font="Space Mono" size={9.5} color="#555049" letterSpacing={0.3}>MAC-HUB</Text>
          <Vector name="S2SubArrow" w={16} h={8} d="M0 4 L12 4 M9 1 L13 4 L9 7" stroke="#BD2B19" strokeWidth={1.3} strokeCap="round" strokeJoin="round" />
          <Text font="Space Mono" size={9.5} color="#555049" letterSpacing={0.3}>SPAIN-1 (127.0.0.1:8765)  ·  AC LOCKED</Text>
        </Frame>
      </Frame>

      
      <Frame name="S2ColHead" position="absolute" x={0} y={176} w={650} h={24} bg="#ECE5D6" flex="row" items="center" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
        <Frame w={52} h={24} flex="row" justify="center" items="center" stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
          <Text font="Space Mono" size={8} weight="bold" color="#555049" letterSpacing={0.8}>#</Text>
        </Frame>
        <Frame w={154} h={24} flex="row" items="center" pl={14} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
          <Text font="Space Mono" size={8} weight="bold" color="#555049" letterSpacing={0.9}>STAGE</Text>
        </Frame>
        <Frame w={314} h={24} flex="row" items="center" pl={14} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
          <Text font="Space Mono" size={8} weight="bold" color="#555049" letterSpacing={0.9}>VERIFICATION DETAIL</Text>
        </Frame>
        <Frame w={130} h={24} flex="row" justify="end" items="center" pr={18}>
          <Text font="Space Mono" size={8} weight="bold" color="#555049" letterSpacing={0.9}>STATUS</Text>
        </Frame>
      </Frame>

      
      <Frame name="S2Checklist" position="absolute" x={0} y={200} w={650} h={300} flex="col" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1.5, left: 0 }}>
        
        <Frame name="CheckRow01" w={650} h={50} flex="row" items="center" bg="#F6F1E7" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
          <Frame name="CheckNum01" w={52} h={50} flex="row" justify="center" items="center" gap={6} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Rectangle name="CheckBox01" w={9} h={9} bg="#1638A6" />
            <Text name="CheckIdx01" font="Space Mono" size={11} weight="bold" color="#555049" fontFeatures={{ tnum: true }}>01</Text>
          </Frame>
          <Frame name="CheckName01" w={154} h={50} flex="row" items="center" pl={14} pr={8} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Text name="CheckTitle01" font="Space Grotesk" size={13.5} weight="bold" color="#111111" letterSpacing={0.3}>SHA-256</Text>
          </Frame>
          <Frame name="CheckSpec01" w={314} h={50} flex="row" items="center" pl={14} pr={10} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Text name="CheckDesc01" font="Space Mono" size={10} color="#555049" letterSpacing={0.2}>BINARY INTEGRITY MATCH · 6.02 MiB</Text>
          </Frame>
          <Frame name="CheckRes01" w={130} h={50} flex="row" justify="end" items="center" pr={18}>
            <Text name="CheckVal01" font="Space Mono" size={12} weight="bold" color="#1638A6" letterSpacing={0.5} fontFeatures={{ tnum: true }}>VERIFIED</Text>
          </Frame>
        </Frame>
        <Frame name="CheckRow02" w={650} h={50} flex="row" items="center" bg="#F6F1E7" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
          <Frame name="CheckNum02" w={52} h={50} flex="row" justify="center" items="center" gap={6} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Rectangle name="CheckBox02" w={9} h={9} bg="#1638A6" />
            <Text name="CheckIdx02" font="Space Mono" size={11} weight="bold" color="#555049" fontFeatures={{ tnum: true }}>02</Text>
          </Frame>
          <Frame name="CheckName02" w={154} h={50} flex="row" items="center" pl={14} pr={8} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Text name="CheckTitle02" font="Space Grotesk" size={13.5} weight="bold" color="#111111" letterSpacing={0.3}>TOKEN 64-HEX</Text>
          </Frame>
          <Frame name="CheckSpec02" w={314} h={50} flex="row" items="center" pl={14} pr={10} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Text name="CheckDesc02" font="Space Mono" size={10} color="#555049" letterSpacing={0.2}>CSPRNG 256-BIT BEARER ISSUED</Text>
          </Frame>
          <Frame name="CheckRes02" w={130} h={50} flex="row" justify="end" items="center" pr={18}>
            <Text name="CheckVal02" font="Space Mono" size={12} weight="bold" color="#111111" letterSpacing={0.5} fontFeatures={{ tnum: true }}>ISSUED</Text>
          </Frame>
        </Frame>
        <Frame name="CheckRow03" w={650} h={50} flex="row" items="center" bg="#F6F1E7" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
          <Frame name="CheckNum03" w={52} h={50} flex="row" justify="center" items="center" gap={6} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Rectangle name="CheckBox03" w={9} h={9} bg="#1638A6" />
            <Text name="CheckIdx03" font="Space Mono" size={11} weight="bold" color="#555049" fontFeatures={{ tnum: true }}>03</Text>
          </Frame>
          <Frame name="CheckName03" w={154} h={50} flex="row" items="center" pl={14} pr={8} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Text name="CheckTitle03" font="Space Grotesk" size={13.5} weight="bold" color="#111111" letterSpacing={0.3}>ACL LOCK</Text>
          </Frame>
          <Frame name="CheckSpec03" w={314} h={50} flex="row" items="center" pl={14} pr={10} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Text name="CheckDesc03" font="Space Mono" size={10} color="#555049" letterSpacing={0.2}>OWNER-ONLY DACL APPLIED · NT AUTHORITY</Text>
          </Frame>
          <Frame name="CheckRes03" w={130} h={50} flex="row" justify="end" items="center" pr={18}>
            <Text name="CheckVal03" font="Space Mono" size={12} weight="bold" color="#111111" letterSpacing={0.5} fontFeatures={{ tnum: true }}>0600 EQ</Text>
          </Frame>
        </Frame>
        <Frame name="CheckRow04" w={650} h={50} flex="row" items="center" bg="#F6F1E7" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
          <Frame name="CheckNum04" w={52} h={50} flex="row" justify="center" items="center" gap={6} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Rectangle name="CheckBox04" w={9} h={9} bg="#1638A6" />
            <Text name="CheckIdx04" font="Space Mono" size={11} weight="bold" color="#555049" fontFeatures={{ tnum: true }}>04</Text>
          </Frame>
          <Frame name="CheckName04" w={154} h={50} flex="row" items="center" pl={14} pr={8} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Text name="CheckTitle04" font="Space Grotesk" size={13.5} weight="bold" color="#111111" letterSpacing={0.3}>TLS SERVE</Text>
          </Frame>
          <Frame name="CheckSpec04" w={314} h={50} flex="row" items="center" pl={14} pr={10} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Text name="CheckDesc04" font="Space Mono" size={10} color="#555049" letterSpacing={0.2}>LOOPBACK CERTIFICATE · 127.0.0.1</Text>
          </Frame>
          <Frame name="CheckRes04" w={130} h={50} flex="row" justify="end" items="center" pr={18}>
            <Text name="CheckVal04" font="Space Mono" size={12} weight="bold" color="#1638A6" letterSpacing={0.5} fontFeatures={{ tnum: true }}>ACTIVE</Text>
          </Frame>
        </Frame>
        <Frame name="CheckRow05" w={650} h={50} flex="row" items="center" bg="#F6F1E7" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
          <Frame name="CheckNum05" w={52} h={50} flex="row" justify="center" items="center" gap={6} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Rectangle name="CheckBox05" w={9} h={9} bg="#1638A6" />
            <Text name="CheckIdx05" font="Space Mono" size={11} weight="bold" color="#555049" fontFeatures={{ tnum: true }}>05</Text>
          </Frame>
          <Frame name="CheckName05" w={154} h={50} flex="row" items="center" pl={14} pr={8} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Text name="CheckTitle05" font="Space Grotesk" size={13.5} weight="bold" color="#111111" letterSpacing={0.3}>DAEMON</Text>
          </Frame>
          <Frame name="CheckSpec05" w={314} h={50} flex="row" items="center" pl={14} pr={10} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Text name="CheckDesc05" font="Space Mono" size={10} color="#555049" letterSpacing={0.2}>BACKGROUND SERVICE · AUTO-START</Text>
          </Frame>
          <Frame name="CheckRes05" w={130} h={50} flex="row" justify="end" items="center" pr={18}>
            <Text name="CheckVal05" font="Space Mono" size={12} weight="bold" color="#111111" letterSpacing={0.5} fontFeatures={{ tnum: true }}>PID 4812</Text>
          </Frame>
        </Frame>
        <Frame name="CheckRow06" w={650} h={50} flex="row" items="center" bg="#F9DDD8" stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 0, left: 0 }}>
          <Frame name="CheckNum06" w={52} h={50} flex="row" justify="center" items="center" gap={6} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Rectangle name="CheckBox06" w={9} h={9} bg="#E8432E" />
            <Text name="CheckIdx06" font="Space Mono" size={11} weight="bold" color="#555049" fontFeatures={{ tnum: true }}>06</Text>
          </Frame>
          <Frame name="CheckName06" w={154} h={50} flex="row" items="center" pl={14} pr={8} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Text name="CheckTitle06" font="Space Grotesk" size={13.5} weight="bold" color="#111111" letterSpacing={0.3}>HEALTH 14ms</Text>
          </Frame>
          <Frame name="CheckSpec06" w={314} h={50} flex="row" items="center" pl={14} pr={10} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
            <Text name="CheckDesc06" font="Space Mono" size={10} color="#8D2A1D" letterSpacing={0.2}>GET /healthz · HTTP 200 OK · 30 TOOLS</Text>
          </Frame>
          <Frame name="CheckRes06" w={130} h={50} flex="row" justify="end" items="center" pr={18}>
            <Text name="CheckVal06" font="Space Mono" size={12} weight="bold" color="#BD2B19" letterSpacing={0.5} fontFeatures={{ tnum: true }}>14 ms</Text>
          </Frame>
        </Frame>
      </Frame>

      
      <Frame name="S2FootProof" position="absolute" x={0} y={500} w={650} h={88} flex="row" items="center">
        <Frame name="S2PunchLeft" w={308} h={88} flex="row" items="center" pl={22} gap={16} stroke="#111111" strokeWeights={{ top: 0, right: 1, bottom: 0, left: 0 }}>
          
          <Ellipse name="S2PunchedHole" w={38} h={38} bg="#D8D0C1" stroke="#111111" strokeWidth={1.5} />
          <Frame flex="col" gap={3}>
            <Text font="Space Mono" size={9.5} weight="bold" color="#111111" letterSpacing={0.9}>RECEIPT NO. 00419-V</Text>
            <Text font="Space Mono" size={8.5} color="#555049">30 TOOLS ARMED  ·  0 ERRORS</Text>
            <Frame flex="row" items="center" gap={6}>
              <Text font="Space Mono" size={8.5} weight="bold" color="#BD2B19" letterSpacing={0.6}>STUB B DETACHED</Text>
              <Vector name="DetachArrow" w={16} h={8} d="M0 4 L12 4 M9 1 L13 4 L9 7" stroke="#BD2B19" strokeWidth={1.4} strokeCap="round" strokeJoin="round" />
            </Frame>
          </Frame>
        </Frame>
        <Frame name="S2BarcodeRight" w={342} h={88} flex="col" justify="center" pl={22} gap={6}>
          <Frame name="S2Barcode" w={252} h={36}>
            <Rectangle name="Bar0" x={0.0} y={0.0} w={3} h={36} bg="#111111" />
        <Rectangle name="Bar2" x={5.0} y={0.0} w={5} h={36} bg="#111111" />
        <Rectangle name="Bar4" x={12.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar6" x={17.0} y={0.0} w={4} h={36} bg="#111111" />
        <Rectangle name="Bar8" x={23.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar10" x={27.0} y={0.0} w={6} h={36} bg="#111111" />
        <Rectangle name="Bar12" x={35.0} y={0.0} w={3} h={36} bg="#111111" />
        <Rectangle name="Bar14" x={40.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar16" x={46.0} y={0.0} w={5} h={36} bg="#111111" />
        <Rectangle name="Bar18" x={53.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar20" x={57.0} y={0.0} w={4} h={36} bg="#111111" />
        <Rectangle name="Bar22" x={64.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar24" x={68.0} y={0.0} w={6} h={36} bg="#111111" />
        <Rectangle name="Bar26" x={76.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar28" x={81.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar30" x={87.0} y={0.0} w={4} h={36} bg="#111111" />
        <Rectangle name="Bar32" x={93.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar34" x={97.0} y={0.0} w={5} h={36} bg="#111111" />
        <Rectangle name="Bar36" x={104.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar38" x={109.0} y={0.0} w={4} h={36} bg="#111111" />
        <Rectangle name="Bar40" x={115.0} y={0.0} w={3} h={36} bg="#111111" />
        <Rectangle name="Bar42" x={120.0} y={0.0} w={6} h={36} bg="#111111" />
        <Rectangle name="Bar44" x={128.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar46" x={132.0} y={0.0} w={4} h={36} bg="#111111" />
        <Rectangle name="Bar48" x={138.0} y={0.0} w={5} h={36} bg="#111111" />
        <Rectangle name="Bar50" x={145.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar52" x={150.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar54" x={154.0} y={0.0} w={4} h={36} bg="#111111" />
        <Rectangle name="Bar56" x={160.0} y={0.0} w={2} h={36} bg="#111111" />
        <Rectangle name="Bar58" x={165.0} y={0.0} w={6} h={36} bg="#111111" />
          </Frame>
          <Text font="Space Mono" size={9} weight="bold" color="#111111" letterSpacing={1.5} fontFeatures={{ tnum: true }}>AT-2026-S1-COMMISSIONED</Text>
        </Frame>
      </Frame>

      
      <Frame name="S2BotBar" position="absolute" x={0} y={588} w={650} h={32} bg="#111111" flex="row" justify="between" items="center" px={22}>
        <Text font="Space Mono" size={8.5} color="#F6F1E7" letterSpacing={1.0}>HOST: SPAIN-1  ·  PORT 8765</Text>
        <Text font="Space Mono" size={8.5} color="#C8C1B4" letterSpacing={0.8}>STAMPED &amp; ARCHIVED</Text>
        <Text font="Space Mono" size={8.5} weight="bold" color="#E8432E" letterSpacing={0.8}>SEQ 00419 / V</Text>
      </Frame>
    </Frame>

    
    <Vector name="S2TearRight" position="absolute" x={649.0} y={10.0} w={5.0} h={600.0} d="M0 0 L5.0 6.0 L0 12.0 L5.0 18.0 L0 24.0 L5.0 30.0 L0 36.0 L5.0 42.0 L0 48.0 L5.0 54.0 L0 60.0 L5.0 66.0 L0 72.0 L5.0 78.0 L0 84.0 L5.0 90.0 L0 96.0 L5.0 102.0 L0 108.0 L5.0 114.0 L0 120.0 L5.0 126.0 L0 132.0 L5.0 138.0 L0 144.0 L5.0 150.0 L0 156.0 L5.0 162.0 L0 168.0 L5.0 174.0 L0 180.0 L5.0 186.0 L0 192.0 L5.0 198.0 L0 204.0 L5.0 210.0 L0 216.0 L5.0 222.0 L0 228.0 L5.0 234.0 L0 240.0 L5.0 246.0 L0 252.0 L5.0 258.0 L0 264.0 L5.0 270.0 L0 276.0 L5.0 282.0 L0 288.0 L5.0 294.0 L0 300.0 L5.0 306.0 L0 312.0 L5.0 318.0 L0 324.0 L5.0 330.0 L0 336.0 L5.0 342.0 L0 348.0 L5.0 354.0 L0 360.0 L5.0 366.0 L0 372.0 L5.0 378.0 L0 384.0 L5.0 390.0 L0 396.0 L5.0 402.0 L0 408.0 L5.0 414.0 L0 420.0 L5.0 426.0 L0 432.0 L5.0 438.0 L0 444.0 L5.0 450.0 L0 456.0 L5.0 462.0 L0 468.0 L5.0 474.0 L0 480.0 L5.0 486.0 L0 492.0 L5.0 498.0 L0 504.0 L5.0 510.0 L0 516.0 L5.0 522.0 L0 528.0 L5.0 534.0 L0 540.0 L5.0 546.0 L0 552.0 L5.0 558.0 L0 564.0 L5.0 570.0 L0 576.0 L5.0 582.0 L0 588.0 L5.0 594.0 L0 600.0 Z" bg="#F6F1E7" stroke="#111111" strokeWidth={1} />

    
    
    <Frame name="StampFrame" position="absolute" x={432} y={27} w={180} h={180} rotate={-14}>
      <Frame name="StampSvgSlot" position="absolute" x={0} y={0} w={180} h={180} />
      <Frame name="StampCenterBand" position="absolute" x={46} y={73} w={88} h={34} bg="#F6F1E7" opacity={0.94} flex="col" justify="center" items="center" gap={1}>
        <Text name="StampLine1" font="Space Grotesk" size={13.5} weight="bold" color="#BD2B19" letterSpacing={1.4} textAlign="center">SPAIN-1</Text>
        <Text name="StampLine2" font="Bricolage Grotesque" size={15.5} weight="bold" color="#BD2B19" letterSpacing={0.6} textAlign="center" lineHeight="95%">VERIFIED</Text>
      </Frame>
    </Frame>

    
    <Line name="S2GapGuide" x={663} y={12} w={0} h={596} stroke="#C2B9A8" strokeWidth={1} strokeDash="4 6" />

    
    <Rectangle name="S2StubShadow" position="absolute" x={682} y={34} w={230} h={566} bg="#1638A6" opacity={0.24} rotate={2.2} />

    
    <Frame name="S2VoucherWrap" position="absolute" x={671} y={27} w={235} h={566} rotate={2.2}>
      <Vector name="S2TearLeft" position="absolute" x={0.0} y={10.0} w={5.0} h={546.0} d="M5.0 0 L0 6.0 L5.0 12.0 L0 18.0 L5.0 24.0 L0 30.0 L5.0 36.0 L0 42.0 L5.0 48.0 L0 54.0 L5.0 60.0 L0 66.0 L5.0 72.0 L0 78.0 L5.0 84.0 L0 90.0 L5.0 96.0 L0 102.0 L5.0 108.0 L0 114.0 L5.0 120.0 L0 126.0 L5.0 132.0 L0 138.0 L5.0 144.0 L0 150.0 L5.0 156.0 L0 162.0 L5.0 168.0 L0 174.0 L5.0 180.0 L0 186.0 L5.0 192.0 L0 198.0 L5.0 204.0 L0 210.0 L5.0 216.0 L0 222.0 L5.0 228.0 L0 234.0 L5.0 240.0 L0 246.0 L5.0 252.0 L0 258.0 L5.0 264.0 L0 270.0 L5.0 276.0 L0 282.0 L5.0 288.0 L0 294.0 L5.0 300.0 L0 306.0 L5.0 312.0 L0 318.0 L5.0 324.0 L0 330.0 L5.0 336.0 L0 342.0 L5.0 348.0 L0 354.0 L5.0 360.0 L0 366.0 L5.0 372.0 L0 378.0 L5.0 384.0 L0 390.0 L5.0 396.0 L0 402.0 L5.0 408.0 L0 414.0 L5.0 420.0 L0 426.0 L5.0 432.0 L0 438.0 L5.0 444.0 L0 450.0 L5.0 456.0 L0 462.0 L5.0 468.0 L0 474.0 L5.0 480.0 L0 486.0 L5.0 492.0 L0 498.0 L5.0 504.0 L0 510.0 L5.0 516.0 L0 522.0 L5.0 528.0 L0 534.0 L5.0 540.0 Z" bg="#ECE5D6" stroke="#111111" strokeWidth={1} />
      <Frame name="S2VoucherStub" position="absolute" x={5} y={0} w={230} h={566} bg="#ECE5D6" stroke="#111111" strokeWidth={1.5} overflow="hidden">
      
      <Frame name="VchTop" position="absolute" x={0} y={0} w={230} h={34} bg="#BD2B19" flex="row" justify="center" items="center">
        <Text font="Space Mono" size={9} weight="bold" color="#F6F1E7" letterSpacing={1.1}>BEARER VOUCHER · TORN</Text>
      </Frame>

      
      <Frame name="VchHead" position="absolute" x={0} y={34} w={230} h={58} flex="col" justify="center" px={16} gap={2} stroke="#111111" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }}>
        <Frame flex="row" justify="between" items="center" w={198}>
          <Text font="Space Grotesk" size={13.5} weight="bold" color="#111111" letterSpacing={0.3}>STUB B · SECRET</Text>
          <Ellipse name="VchPunchedHole" w={16} h={16} bg="#D8D0C1" stroke="#111111" strokeWidth={1.2} />
        </Frame>
        <Text font="Space Mono" size={8} color="#555049" letterSpacing={0.5}>HOST: SPAIN-1  ·  PORT 8765</Text>
      </Frame>

      
      <Frame name="VchTokenBox" position="absolute" x={16} y={106} w={198} h={86} bg="#111111" flex="col" justify="center" items="center" gap={5} px={10}>
        <Text font="Space Mono" size={8} weight="bold" color="#E8432E" letterSpacing={1.1}>TOKEN · 64-HEX (MASKED)</Text>
        <Text font="Space Mono" size={19} weight="bold" color="#F6F1E7" letterSpacing={0.9} fontFeatures={{ tnum: true }}>9f4c••••a81e</Text>
        <Text font="Space Mono" size={7.5} color="#C4BDB0" letterSpacing={0.6}>ONE-TIME REVEAL · STORE SAFE</Text>
      </Frame>

      
      <Frame name="VchActions" position="absolute" x={16} y={210} w={198} h={208} flex="col" gap={10}>
        
        <Frame name="BtnCopyToken" w={198} h={42} bg="#1638A6" stroke="#111111" strokeWidth={1.5} flex="row" justify="between" items="center" px={14}>
          <Text font="Space Mono" size={11} weight="bold" color="#F6F1E7" letterSpacing={1.0}>COPY TOKEN</Text>
          <Text font="Space Mono" size={12} weight="bold" color="#F6F1E7">↗</Text>
        </Frame>
        
        <Frame name="BtnCopyMcp" w={198} h={42} bg="#F6F1E7" stroke="#111111" strokeWidth={1.5} flex="row" justify="between" items="center" px={14}>
          <Text font="Space Mono" size={11} weight="bold" color="#111111" letterSpacing={1.0}>COPY MCP</Text>
          <Text font="Space Mono" size={12} color="#111111">→</Text>
        </Frame>
        
        <Frame name="BtnCopyFleet" w={198} h={42} bg="#F6F1E7" stroke="#111111" strokeWidth={1.5} flex="row" justify="between" items="center" px={14}>
          <Text font="Space Mono" size={11} weight="bold" color="#111111" letterSpacing={1.0}>COPY FLEET</Text>
          <Text font="Space Mono" size={12} color="#111111">→</Text>
        </Frame>
        
        <Frame name="BtnOpenUiWrap" w={198} h={46}>
          <Rectangle name="OpenUiShadow" position="absolute" x={4} y={4} w={194} h={42} bg="#111111" />
          <Frame name="BtnOpenUi" position="absolute" x={0} y={0} w={194} h={42} bg="#BD2B19" stroke="#111111" strokeWidth={1.5} flex="row" justify="between" items="center" px={14}>
            <Text font="Space Mono" size={11.5} weight="bold" color="#F6F1E7" letterSpacing={1.1}>OPEN /UI</Text>
            <Vector name="OpenArrow" w={9} h={11} d="M0 0 L9 5.5 L0 11 Z" bg="#F6F1E7" />
          </Frame>
        </Frame>
      </Frame>

      
      <Frame name="VchSpecs" position="absolute" x={16} y={434} w={198} h={34} flex="row" justify="between" items="center" stroke="#111111" strokeWeights={{ top: 1, right: 0, bottom: 1, left: 0 }}>
        <Text font="Space Mono" size={8} weight="bold" color="#BD2B19">RTT 14ms</Text>
        <Text font="Space Mono" size={8} color="#111111">TLS ON</Text>
        <Text font="Space Mono" size={8} color="#1638A6">ACL 0600</Text>
      </Frame>

      
      <Frame name="VchBarcode" position="absolute" x={16} y={480} w={198} h={46} flex="col" items="center" gap={4}>
        <Frame name="VchBars" w={174} h={26}>
          <Rectangle name="Bar0" x={0.0} y={0.0} w={4} h={26} bg="#111111" />
        <Rectangle name="Bar2" x={6.0} y={0.0} w={2} h={26} bg="#111111" />
        <Rectangle name="Bar4" x={10.0} y={0.0} w={3} h={26} bg="#111111" />
        <Rectangle name="Bar6" x={16.0} y={0.0} w={5} h={26} bg="#111111" />
        <Rectangle name="Bar8" x={23.0} y={0.0} w={2} h={26} bg="#111111" />
        <Rectangle name="Bar10" x={27.0} y={0.0} w={4} h={26} bg="#111111" />
        <Rectangle name="Bar12" x={33.0} y={0.0} w={6} h={26} bg="#111111" />
        <Rectangle name="Bar14" x={41.0} y={0.0} w={2} h={26} bg="#111111" />
        <Rectangle name="Bar16" x={46.0} y={0.0} w={2} h={26} bg="#111111" />
        <Rectangle name="Bar18" x={50.0} y={0.0} w={5} h={26} bg="#111111" />
        <Rectangle name="Bar20" x={57.0} y={0.0} w={2} h={26} bg="#111111" />
        <Rectangle name="Bar22" x={63.0} y={0.0} w={3} h={26} bg="#111111" />
        <Rectangle name="Bar24" x={68.0} y={0.0} w={4} h={26} bg="#111111" />
        <Rectangle name="Bar26" x={74.0} y={0.0} w={2} h={26} bg="#111111" />
        <Rectangle name="Bar28" x={78.0} y={0.0} w={6} h={26} bg="#111111" />
        <Rectangle name="Bar30" x={86.0} y={0.0} w={2} h={26} bg="#111111" />
        <Rectangle name="Bar32" x={91.0} y={0.0} w={2} h={26} bg="#111111" />
        <Rectangle name="Bar34" x={95.0} y={0.0} w={5} h={26} bg="#111111" />
        <Rectangle name="Bar36" x={102.0} y={0.0} w={3} h={26} bg="#111111" />
        <Rectangle name="Bar38" x={107.0} y={0.0} w={4} h={26} bg="#111111" />
        <Rectangle name="Bar40" x={113.0} y={0.0} w={2} h={26} bg="#111111" />
        <Rectangle name="Bar42" x={117.0} y={0.0} w={4} h={26} bg="#111111" />
        </Frame>
        <Text font="Space Mono" size={8} weight="bold" color="#111111" letterSpacing={1.4} fontFeatures={{ tnum: true }}>VOUCH-9F4C-A81E</Text>
      </Frame>

      
      <Frame name="VchBot" position="absolute" x={0} y={538} w={230} h={28} bg="#1638A6" flex="row" justify="center" items="center">
        <Text font="Space Mono" size={8} weight="bold" color="#F6F1E7" letterSpacing={1.0}>KEEP PRIVATE · NO SHARE</Text>
      </Frame>
      </Frame>
    </Frame>
  </Frame>

  
  <Frame name="SheetColophon" position="absolute" x={28} y={673} w={1864} h={18} flex="row" justify="between" items="center">
    <Text font="Space Mono" size={9} color="#555049" letterSpacing={0.9}>ANTICO TRANSIT AUTHORITY  ·  240GSM UNCOATED NEWSPRINT #F6F1E7  ·  NO. 00419</Text>
    <Frame flex="row" items="center" gap={14}>
      <Frame flex="row" items="center" gap={5}>
        <Rectangle w={8} h={8} bg="#1638A6" />
        <Text font="Space Mono" size={9} color="#555049" letterSpacing={0.6}>INK 1: #1638A6</Text>
      </Frame>
      <Frame flex="row" items="center" gap={5}>
        <Rectangle w={8} h={8} bg="#E8432E" />
        <Text font="Space Mono" size={9} color="#555049" letterSpacing={0.6}>INK 2: #E8432E</Text>
      </Frame>
      <Frame flex="row" items="center" gap={5}>
        <Rectangle w={8} h={8} bg="#111111" />
        <Text font="Space Mono" size={9} color="#555049" letterSpacing={0.6}>KEY: #111111</Text>
      </Frame>
      <Text font="Space Mono" size={9} weight="bold" color="#111111" letterSpacing={0.8}>SHEET 02 / 02</Text>
    </Frame>
  </Frame>
</Frame>
