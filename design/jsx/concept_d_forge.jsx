<Frame name="ConceptD_FORGE_Showcase" w={1920} h={700} bg="#110E0C" flex="col" px={24} pt={14} pb={12} gap={8} overflow="hidden">
  <Frame name="ShowcaseHeader" w="fill" h={26} flex="row" justify="between" items="center" pb={4} strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }} stroke="#382F2A">
    <Frame name="HeaderLeft" flex="row" gap={10} items="center">
      <Rectangle w={8} h={8} bg="#F2B84B" />
      <Text size={13} font="Geist Pixel" color="#F2B84B" letterSpacing={0.6}>CONCEPT D // FORGE</Text>
      <Text size={10} font="Space Mono" color="#9E9086">—</Text>
      <Text size={10} font="IBM Plex Mono" color="#C7B9AE">ISOMETRIC MECHA SERVER-TOWER BUILDER</Text>
    </Frame>
    <Frame name="HeaderRight" flex="row" gap={14} items="center">
      <Text size={10} font="Space Mono" color="#9E9086">antico-setup.exe</Text>
      <Text size={10} font="IBM Plex Mono" color="#9E9086">01 LOADOUT &amp; CLASS  ·  02 SECTOR CLEARED</Text>
    </Frame>
  </Frame>

  <Frame name="PairedFrames" w="fill" h={620} flex="row" gap={32} justify="center" items="center">

    <Frame name="Screen01_Loadout" w={920} h={620} bg="#181412" stroke="#4F433C" strokeWidth={1} rounded={3} overflow="hidden" flex="col">
      <Frame name="S1_Titlebar" w={920} h={36} bg="#1E1916" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }} stroke="#382F2A" px={14} flex="row" justify="between" items="center">
        <Frame name="S1_TitleLeft" flex="row" gap={9} items="center">
          <Frame name="S1_Mark" w={12} h={12} bg="#F2B84B" justify="center" items="center">
            <Rectangle w={4} h={4} bg="#181412" />
          </Frame>
          <Text size={13} font="Geist Pixel" color="#F2ECE1" letterSpacing={0.5}>FORGE</Text>
          <Text size={11} font="Space Mono" color="#9E9086">//</Text>
          <Text size={11} font="Space Mono" weight="bold" color="#F2B84B">SPAIN-1</Text>
          <Rectangle w={1} h={14} bg="#382F2A" />
          <Text size={10} font="IBM Plex Mono" color="#C7B9AE">01 // LOADOUT &amp; CLASS</Text>
        </Frame>
        <Frame name="S1_TitleRight" flex="row" gap={16} items="center">
          <Frame name="S1_Steps" flex="row" gap={12} items="center">
            <Frame name="Step01" flex="row" gap={5} items="center"><Rectangle name="Pip01" w={7} h={7} bg="#F2B84B" stroke="#F2B84B" strokeWidth={1} /><Text size={9} font="Space Mono" weight="bold" letterSpacing={0.5} color="#F2B84B">01 LOADOUT</Text></Frame>
<Frame name="Step02" flex="row" gap={5} items="center"><Rectangle name="Pip02" w={7} h={7} bg="transparent" stroke="#4F433C" strokeWidth={1} /><Text size={9} font="Space Mono" weight="bold" letterSpacing={0.5} color="#9E9086">02 DEPLOY</Text></Frame>
<Frame name="Step03" flex="row" gap={5} items="center"><Rectangle name="Pip03" w={7} h={7} bg="transparent" stroke="#4F433C" strokeWidth={1} /><Text size={9} font="Space Mono" weight="bold" letterSpacing={0.5} color="#9E9086">03 IGNITE</Text></Frame>
          </Frame>
          <Frame name="WindowControls" flex="row" gap={4} items="center"><Frame name="WinMin" w={24} h={24} bg="#181412" stroke="#382F2A" strokeWidth={1} rounded={1} justify="center" items="center"><Vector name="MinGlyph" w={8} h={2} d="M0 1 L8 1" stroke="#C7B9AE" strokeWidth={1.2} /></Frame><Frame name="WinMax" w={24} h={24} bg="#181412" stroke="#382F2A" strokeWidth={1} rounded={1} justify="center" items="center"><Vector name="MaxGlyph" w={8} h={8} d="M0.5 0.5 L7.5 0.5 L7.5 7.5 L0.5 7.5 Z" stroke="#C7B9AE" strokeWidth={1.2} /></Frame><Frame name="WinClose" w={24} h={24} bg="#261B18" stroke="#59352B" strokeWidth={1} rounded={1} justify="center" items="center"><Vector name="CloseGlyph" w={8} h={8} d="M1 1 L7 7 M7 1 L1 7" stroke="#D9623B" strokeWidth={1.3} /></Frame></Frame>
        </Frame>
      </Frame>

      <Frame name="S1_Body" w={920} h={584} p={16} flex="row" gap={16}>
        <Frame name="S1_LeftBay" w={432} h={552} bg="#221D19" stroke="#382F2A" strokeWidth={1} rounded={2} p={12} flex="col" gap={8}>
          <Frame name="S1_BayHeader" w="fill" h={22} flex="row" justify="between" items="center">
            <Text size={10} font="Space Mono" weight="bold" letterSpacing={0.6} color="#C7B9AE">BAY-01 // ASSEMBLY VIEWPORT</Text>
            <Frame name="S1_NodeBadge" px={7} py={3} bg="#2D2414" stroke="#F2B84B" strokeWidth={1} rounded={1} flex="row" gap={5} items="center">
              <Rectangle w={4} h={4} bg="#F2B84B" />
              <Text size={9.5} font="Space Mono" weight="bold" letterSpacing={0.5} color="#F2B84B">SPAIN-1 // LVL 01</Text>
            </Frame>
          </Frame>

          <Frame name="S1_Viewport" w={406} h={302} bg="#14110F" stroke="#382F2A" strokeWidth={1} rounded={1} overflow="hidden">
            <Rectangle name="GridH44" x={12} y={44} w={382} h={1} bg="#241E1B" opacity={0.6} />
<Rectangle name="GridH88" x={12} y={88} w={382} h={1} bg="#241E1B" opacity={0.6} />
<Rectangle name="GridH132" x={12} y={132} w={382} h={1} bg="#241E1B" opacity={0.6} />
<Rectangle name="GridH176" x={12} y={176} w={382} h={1} bg="#241E1B" opacity={0.6} />
<Rectangle name="GridH220" x={12} y={220} w={382} h={1} bg="#241E1B" opacity={0.6} />
<Rectangle name="GridH264" x={12} y={264} w={382} h={1} bg="#241E1B" opacity={0.6} />
<Rectangle name="GridV52" x={52} y={12} w={1} h={278} bg="#241E1B" opacity={0.6} />
<Rectangle name="GridV104" x={104} y={12} w={1} h={278} bg="#241E1B" opacity={0.6} />
<Rectangle name="GridV156" x={156} y={12} w={1} h={278} bg="#241E1B" opacity={0.6} />
<Rectangle name="GridV208" x={208} y={12} w={1} h={278} bg="#241E1B" opacity={0.6} />
<Rectangle name="GridV260" x={260} y={12} w={1} h={278} bg="#241E1B" opacity={0.6} />
<Rectangle name="GridV312" x={312} y={12} w={1} h={278} bg="#241E1B" opacity={0.6} />
<Rectangle name="GridV364" x={364} y={12} w={1} h={278} bg="#241E1B" opacity={0.6} />
            <Frame name="S1_IsoWrap" x={67} y={24} w={272} h={255}>
              <svg viewBox="0 0 320 300" width="272" height="255">
<polygon points="160,179.12 259.45,236.54 160,293.96 60.55,236.54" fill="#0E0B0A" fill-opacity="0.45" stroke="none"/>
<line x1="160" y1="137.36" x2="292.61" y2="213.92" stroke="#4F433C" stroke-width="0.7" stroke-dasharray="3 4" stroke-opacity="0.45"/>
<line x1="292.61" y1="213.92" x2="160" y2="290.48" stroke="#4F433C" stroke-width="0.7" stroke-dasharray="3 4" stroke-opacity="0.45"/>
<line x1="160" y1="290.48" x2="27.39" y2="213.92" stroke="#4F433C" stroke-width="0.7" stroke-dasharray="3 4" stroke-opacity="0.45"/>
<line x1="27.39" y1="213.92" x2="160" y2="137.36" stroke="#4F433C" stroke-width="0.7" stroke-dasharray="3 4" stroke-opacity="0.45"/>
<polygon points="57.53,222.62 160,281.78 160,271.34 57.53,212.18" fill="#1A1513" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="262.47,222.62 160,281.78 160,271.34 262.47,212.18" fill="#14100E" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="160,153.02 262.47,212.18 160,271.34 57.53,212.18" fill="#26201D" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="68.08,224.36 83.15,233.06 83.15,230.45 68.08,221.75" fill="#363E3C" fill-opacity="0.85" stroke="none"/>
<polygon points="251.92,224.36 236.85,233.06 236.85,230.45 251.92,221.75" fill="#232928" fill-opacity="0.85" stroke="none"/>
<polygon points="101.23,243.5 116.3,252.2 116.3,249.59 101.23,240.89" fill="#363E3C" fill-opacity="0.85" stroke="none"/>
<polygon points="218.77,243.5 203.7,252.2 203.7,249.59 218.77,240.89" fill="#232928" fill-opacity="0.85" stroke="none"/>
<polygon points="134.38,262.64 149.45,271.34 149.45,268.73 134.38,260.03" fill="#363E3C" fill-opacity="0.85" stroke="none"/>
<polygon points="185.62,262.64 170.55,271.34 170.55,268.73 185.62,260.03" fill="#232928" fill-opacity="0.85" stroke="none"/>
<polygon points="36.44,212.18 160,283.52 160,271.34 36.44,200" fill="#26201D" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="283.56,212.18 160,283.52 160,271.34 283.56,200" fill="#1D1816" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="160,128.66 283.56,200 160,271.34 36.44,200" fill="#2D2622" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<line x1="172.06" y1="137.36" x2="51.5" y2="206.96" stroke="#3F352F" stroke-width="0.65"/>
<line x1="147.94" y1="137.36" x2="268.5" y2="206.96" stroke="#3F352F" stroke-width="0.65"/>
<line x1="184.11" y1="144.32" x2="63.56" y2="213.92" stroke="#3F352F" stroke-width="0.65"/>
<line x1="135.89" y1="144.32" x2="256.44" y2="213.92" stroke="#3F352F" stroke-width="0.65"/>
<line x1="196.17" y1="151.28" x2="75.61" y2="220.88" stroke="#3F352F" stroke-width="0.65"/>
<line x1="123.83" y1="151.28" x2="244.39" y2="220.88" stroke="#3F352F" stroke-width="0.65"/>
<line x1="208.22" y1="158.24" x2="87.67" y2="227.84" stroke="#3F352F" stroke-width="0.65"/>
<line x1="111.78" y1="158.24" x2="232.33" y2="227.84" stroke="#3F352F" stroke-width="0.65"/>
<line x1="220.28" y1="165.2" x2="99.72" y2="234.8" stroke="#3F352F" stroke-width="0.65"/>
<line x1="99.72" y1="165.2" x2="220.28" y2="234.8" stroke="#3F352F" stroke-width="0.65"/>
<line x1="232.33" y1="172.16" x2="111.78" y2="241.76" stroke="#3F352F" stroke-width="0.65"/>
<line x1="87.67" y1="172.16" x2="208.22" y2="241.76" stroke="#3F352F" stroke-width="0.65"/>
<line x1="244.39" y1="179.12" x2="123.83" y2="248.72" stroke="#3F352F" stroke-width="0.65"/>
<line x1="75.61" y1="179.12" x2="196.17" y2="248.72" stroke="#3F352F" stroke-width="0.65"/>
<line x1="256.44" y1="186.08" x2="135.89" y2="255.68" stroke="#3F352F" stroke-width="0.65"/>
<line x1="63.56" y1="186.08" x2="184.11" y2="255.68" stroke="#3F352F" stroke-width="0.65"/>
<line x1="268.5" y1="193.04" x2="147.94" y2="262.64" stroke="#3F352F" stroke-width="0.65"/>
<line x1="51.5" y1="193.04" x2="172.06" y2="262.64" stroke="#3F352F" stroke-width="0.65"/>
<line x1="45.48" y1="200" x2="160" y2="266.12" stroke="#6B5B51" stroke-width="0.8"/>
<line x1="274.52" y1="200" x2="160" y2="266.12" stroke="#6B5B51" stroke-width="0.8"/>
<polygon points="80.14,218.27 128.36,246.11 123.83,248.72 75.61,220.88" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="239.86,218.27 244.39,220.88 196.17,248.72 191.64,246.11" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="150.96,133.88 160,139.1 160,130.4 150.96,125.18" fill="#26201D" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="169.04,133.88 160,139.1 160,130.4 169.04,125.18" fill="#1D1816" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="160,119.96 169.04,125.18 160,130.4 150.96,125.18" fill="#463B34" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="154.73,125.18 160,128.23 160,124.75 154.73,121.7" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="165.27,125.18 160,128.23 160,124.75 165.27,121.7" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="160,118.65 165.27,121.7 160,124.75 154.73,121.7" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="265.48,200 274.52,205.22 274.52,196.52 265.48,191.3" fill="#26201D" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="283.56,200 274.52,205.22 274.52,196.52 283.56,191.3" fill="#1D1816" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="274.52,186.08 283.56,191.3 274.52,196.52 265.48,191.3" fill="#463B34" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="269.25,191.3 274.52,194.34 274.52,190.86 269.25,187.82" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="279.8,191.3 274.52,194.34 274.52,190.86 279.8,187.82" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="274.52,184.78 279.8,187.82 274.52,190.86 269.25,187.82" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="36.44,200 45.48,205.22 45.48,196.52 36.44,191.3" fill="#26201D" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="54.52,200 45.48,205.22 45.48,196.52 54.52,191.3" fill="#1D1816" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="45.48,186.08 54.52,191.3 45.48,196.52 36.44,191.3" fill="#463B34" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="40.2,191.3 45.48,194.34 45.48,190.86 40.2,187.82" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="50.75,191.3 45.48,194.34 45.48,190.86 50.75,187.82" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="45.48,184.78 50.75,187.82 45.48,190.86 40.2,187.82" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="150.96,266.12 160,271.34 160,262.64 150.96,257.42" fill="#26201D" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="169.04,266.12 160,271.34 160,262.64 169.04,257.42" fill="#1D1816" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="160,252.2 169.04,257.42 160,262.64 150.96,257.42" fill="#463B34" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="154.73,257.42 160,260.47 160,256.99 154.73,253.94" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="165.27,257.42 160,260.47 160,256.99 165.27,253.94" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="160,250.89 165.27,253.94 160,256.99 154.73,253.94" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="81.64,200 160,245.24 160,226.1 81.64,180.86" fill="#26201D" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="238.36,200 160,245.24 160,226.1 238.36,180.86" fill="#1D1816" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="160,135.62 238.36,180.86 160,226.1 81.64,180.86" fill="#382F2A" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="72.6,200 160,250.46 160,243.5 72.6,193.04" fill="#221C19" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="247.4,200 160,250.46 160,243.5 247.4,193.04" fill="#191412" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="160,142.58 247.4,193.04 160,243.5 72.6,193.04" fill="#382F2A" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<line x1="93.7" y1="196.96" x2="111.78" y2="207.4" stroke="#120F0D" stroke-width="1.8"/>
<line x1="129.86" y1="217.84" x2="147.94" y2="228.28" stroke="#120F0D" stroke-width="1.8"/>
<line x1="226.3" y1="196.96" x2="208.22" y2="207.4" stroke="#120F0D" stroke-width="1.8"/>
<line x1="190.14" y1="217.84" x2="172.06" y2="228.28" stroke="#120F0D" stroke-width="1.8"/>
<line x1="93.7" y1="193.91" x2="111.78" y2="204.35" stroke="#120F0D" stroke-width="1.8"/>
<line x1="129.86" y1="214.79" x2="147.94" y2="225.23" stroke="#120F0D" stroke-width="1.8"/>
<line x1="226.3" y1="193.91" x2="208.22" y2="204.35" stroke="#120F0D" stroke-width="1.8"/>
<line x1="190.14" y1="214.79" x2="172.06" y2="225.23" stroke="#120F0D" stroke-width="1.8"/>
<line x1="93.7" y1="190.87" x2="111.78" y2="201.31" stroke="#120F0D" stroke-width="1.8"/>
<line x1="129.86" y1="211.75" x2="147.94" y2="222.19" stroke="#120F0D" stroke-width="1.8"/>
<line x1="226.3" y1="190.87" x2="208.22" y2="201.31" stroke="#120F0D" stroke-width="1.8"/>
<line x1="190.14" y1="211.75" x2="172.06" y2="222.19" stroke="#120F0D" stroke-width="1.8"/>
<polygon points="114.04,220.44 117.05,222.19 117.05,185.65 114.04,183.91" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="120.07,220.44 117.05,222.19 117.05,185.65 120.07,183.91" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="117.05,182.16 120.07,183.91 117.05,185.65 114.04,183.91" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="120.07,223.93 123.08,225.66 123.08,189.12 120.07,187.39" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="126.1,223.93 123.08,225.66 123.08,189.12 126.1,187.39" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="123.08,185.65 126.1,187.39 123.08,189.12 120.07,187.39" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="199.93,220.44 202.95,222.19 202.95,185.65 199.93,183.91" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="205.96,220.44 202.95,222.19 202.95,185.65 205.96,183.91" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="202.95,182.16 205.96,183.91 202.95,185.65 199.93,183.91" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="193.9,223.93 196.92,225.66 196.92,189.12 193.9,187.39" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="199.93,223.93 196.92,225.66 196.92,189.12 199.93,187.39" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="196.92,185.65 199.93,187.39 196.92,189.12 193.9,187.39" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="87.67,180.86 160,222.62 160,210.44 87.67,168.68" fill="#26201D" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="232.33,180.86 160,222.62 160,210.44 232.33,168.68" fill="#1D1816" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="160,126.92 232.33,168.68 160,210.44 87.67,168.68" fill="#382F2A" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="160,132.14 223.29,168.68 160,205.22 96.71,168.68" fill="#120F0D" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<line x1="160" y1="146.06" x2="199.18" y2="168.68" stroke="#413726" stroke-width="1.1"/>
<line x1="199.18" y1="168.68" x2="160" y2="191.3" stroke="#413726" stroke-width="1.1"/>
<line x1="160" y1="191.3" x2="120.82" y2="168.68" stroke="#63543A" stroke-width="1.1"/>
<line x1="120.82" y1="168.68" x2="160" y2="146.06" stroke="#63543A" stroke-width="1.1"/>
<polygon points="147.94,133.88 220.28,175.64 220.28,104.3 147.94,62.54" fill="#26201D" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="232.33,168.68 220.28,175.64 220.28,104.3 232.33,97.34" fill="#1D1816" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="160,55.58 232.33,97.34 220.28,104.3 147.94,62.54" fill="#382F2A" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="87.67,168.68 99.72,175.64 99.72,104.3 87.67,97.34" fill="#26201D" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="160,140.84 99.72,175.64 99.72,104.3 160,69.5" fill="#1D1816" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="147.94,62.54 160,69.5 99.72,104.3 87.67,97.34" fill="#382F2A" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="164.52,136.49 209.73,162.59 209.73,156.5 164.52,130.4" fill="#241E1B" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="205.21" cy="156.94" r="1.2" fill="#63543A"/>
<polygon points="155.48,136.49 110.27,162.59 110.27,156.5 155.48,130.4" fill="#1B1614" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="114.79" cy="156.94" r="1.2" fill="#363E3C"/>
<polygon points="164.52,126.05 209.73,152.15 209.73,146.06 164.52,119.96" fill="#241E1B" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="205.21" cy="146.5" r="1.2" fill="#63543A"/>
<polygon points="155.48,126.05 110.27,152.15 110.27,146.06 155.48,119.96" fill="#1B1614" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="114.79" cy="146.5" r="1.2" fill="#363E3C"/>
<polygon points="164.52,115.61 209.73,141.71 209.73,135.62 164.52,109.52" fill="#241E1B" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="205.21" cy="136.06" r="1.2" fill="#63543A"/>
<polygon points="155.48,115.61 110.27,141.71 110.27,135.62 155.48,109.52" fill="#1B1614" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="114.79" cy="136.06" r="1.2" fill="#363E3C"/>
<polygon points="164.52,105.17 209.73,131.27 209.73,125.18 164.52,99.08" fill="#241E1B" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="205.21" cy="125.61" r="1.2" fill="#63543A"/>
<polygon points="155.48,105.17 110.27,131.27 110.27,125.18 155.48,99.08" fill="#1B1614" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="114.79" cy="125.61" r="1.2" fill="#363E3C"/>
<polygon points="164.52,94.73 209.73,120.83 209.73,114.74 164.52,88.64" fill="#241E1B" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="205.21" cy="115.17" r="1.2" fill="#63543A"/>
<polygon points="155.48,94.73 110.27,120.83 110.27,114.74 155.48,88.64" fill="#1B1614" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="114.79" cy="115.17" r="1.2" fill="#363E3C"/>
<polygon points="164.52,84.29 209.73,110.39 209.73,104.3 164.52,78.2" fill="#241E1B" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="205.21" cy="104.73" r="1.2" fill="#63543A"/>
<polygon points="155.48,84.29 110.27,110.39 110.27,104.3 155.48,78.2" fill="#1B1614" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="114.79" cy="104.73" r="1.2" fill="#363E3C"/>
<polygon points="80.89,152.58 90.68,158.24 90.68,154.06 80.89,148.41" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,143.45 90.68,158.24 90.68,154.06 116.3,139.27" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,133.62 116.3,139.27 90.68,154.06 80.89,148.41" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,143.45 229.32,158.24 229.32,154.06 203.7,139.27" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,152.58 229.32,158.24 229.32,154.06 239.11,148.41" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,133.62 239.11,148.41 229.32,154.06 203.7,139.27" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="80.89,143.88 90.68,149.54 90.68,145.36 80.89,139.71" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,134.75 90.68,149.54 90.68,145.36 116.3,130.57" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,124.92 116.3,130.57 90.68,145.36 80.89,139.71" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,134.75 229.32,149.54 229.32,145.36 203.7,130.57" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,143.88 229.32,149.54 229.32,145.36 239.11,139.71" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,124.92 239.11,139.71 229.32,145.36 203.7,130.57" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="80.89,135.19 90.68,140.84 90.68,136.66 80.89,131.01" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,126.05 90.68,140.84 90.68,136.66 116.3,121.87" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,116.22 116.3,121.87 90.68,136.66 80.89,131.01" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,126.05 229.32,140.84 229.32,136.66 203.7,121.87" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,135.19 229.32,140.84 229.32,136.66 239.11,131.01" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,116.22 239.11,131.01 229.32,136.66 203.7,121.87" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="80.89,126.48 90.68,132.14 90.68,127.96 80.89,122.31" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,117.35 90.68,132.14 90.68,127.96 116.3,113.17" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,107.52 116.3,113.17 90.68,127.96 80.89,122.31" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,117.35 229.32,132.14 229.32,127.96 203.7,113.17" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,126.48 229.32,132.14 229.32,127.96 239.11,122.31" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,107.52 239.11,122.31 229.32,127.96 203.7,113.17" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="80.89,117.78 90.68,123.44 90.68,119.26 80.89,113.61" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,108.65 90.68,123.44 90.68,119.26 116.3,104.47" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,98.82 116.3,104.47 90.68,119.26 80.89,113.61" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,108.65 229.32,123.44 229.32,119.26 203.7,104.47" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,117.78 229.32,123.44 229.32,119.26 239.11,113.61" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,98.82 239.11,113.61 229.32,119.26 203.7,104.47" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="80.89,109.08 90.68,114.74 90.68,110.56 80.89,104.91" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,99.95 90.68,114.74 90.68,110.56 116.3,95.77" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,90.12 116.3,95.77 90.68,110.56 80.89,104.91" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,99.95 229.32,114.74 229.32,110.56 203.7,95.77" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,109.08 229.32,114.74 229.32,110.56 239.11,104.91" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,90.12 239.11,104.91 229.32,110.56 203.7,95.77" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="80.89,100.38 90.68,106.04 90.68,101.86 80.89,96.21" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,91.25 90.68,106.04 90.68,101.86 116.3,87.07" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,81.42 116.3,87.07 90.68,101.86 80.89,96.21" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,91.25 229.32,106.04 229.32,101.86 203.7,87.07" fill="#363E3C" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,100.38 229.32,106.04 229.32,101.86 239.11,96.21" fill="#232928" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,81.42 239.11,96.21 229.32,101.86 203.7,87.07" fill="#46504E" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="153.22,146.5 160,150.41 160,79.07 153.22,75.16" fill="#363E3C" stroke="#120F0D" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="166.78,146.5 160,150.41 160,79.07 166.78,75.16" fill="#232928" stroke="#120F0D" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="160,71.24 166.78,75.16 160,79.07 153.22,75.16" fill="#46504E" stroke="#120F0D" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="138.9,168.68 160,180.86 160,170.42 138.9,158.24" fill="#26201D" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="181.1,168.68 160,180.86 160,170.42 181.1,158.24" fill="#1D1816" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="160,146.06 181.1,158.24 160,170.42 138.9,158.24" fill="#463B34" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="147.94,158.24 160,165.2 160,159.98 147.94,153.02" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="172.06,158.24 160,165.2 160,159.98 172.06,153.02" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="160,146.06 172.06,153.02 160,159.98 147.94,153.02" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="160,132.14 193.15,151.28 160,170.42 126.85,151.28" fill="#363E3C" fill-opacity="0.14" stroke="none"/>
<polygon points="155.48,135.62 160,138.23 160,94.73 155.48,92.12" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="164.52,135.62 160,138.23 160,94.73 164.52,92.12" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="160,89.51 164.52,92.12 160,94.73 155.48,92.12" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="188.63,154.76 193.15,157.37 193.15,113.87 188.63,111.26" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="197.67,154.76 193.15,157.37 193.15,113.87 197.67,111.26" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="193.15,108.65 197.67,111.26 193.15,113.87 188.63,111.26" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="122.33,154.76 126.85,157.37 126.85,113.87 122.33,111.26" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="131.37,154.76 126.85,157.37 126.85,113.87 131.37,111.26" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="126.85,108.65 131.37,111.26 126.85,113.87 122.33,111.26" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="156.99,115.61 196.17,138.23 196.17,134.75 156.99,112.13" fill="#63543A" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="199.18,136.49 196.17,138.23 196.17,134.75 199.18,133.01" fill="#413726" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="160,110.39 199.18,133.01 196.17,134.75 156.99,112.13" fill="#7E6B49" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="120.82,136.49 123.83,138.23 123.83,134.75 120.82,133.01" fill="#63543A" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="160,117.35 123.83,138.23 123.83,134.75 160,113.87" fill="#413726" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="156.99,112.13 160,113.87 123.83,134.75 120.82,133.01" fill="#7E6B49" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="156.99,137.36 196.17,159.98 196.17,157.37 156.99,134.75" fill="#63543A" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="199.18,158.24 196.17,159.98 196.17,157.37 199.18,155.63" fill="#413726" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="160,133.01 199.18,155.63 196.17,157.37 156.99,134.75" fill="#7E6B49" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="120.82,158.24 123.83,159.98 123.83,157.37 120.82,155.63" fill="#63543A" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="160,139.1 123.83,159.98 123.83,157.37 160,136.49" fill="#413726" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="156.99,134.75 160,136.49 123.83,157.37 120.82,155.63" fill="#7E6B49" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="135.89,147.8 160,161.72 160,133.88 135.89,119.96" fill="#363E3C" stroke="#0F2C26" stroke-width="1.05" stroke-linejoin="round"/>
<polygon points="184.11,147.8 160,161.72 160,133.88 184.11,119.96" fill="#232928" stroke="#0F2C26" stroke-width="1.05" stroke-linejoin="round"/>
<polygon points="160,106.04 184.11,119.96 160,133.88 135.89,119.96" fill="#46504E" stroke="#0F2C26" stroke-width="1.05" stroke-linejoin="round"/>
<polygon points="160,112.13 173.56,119.96 160,127.79 146.44,119.96" fill="#586361" stroke="#363E3C" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="141.16,144.75 154.73,152.59 154.73,136.93 141.16,129.09" fill="#46504E" stroke="#1B201F" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="178.84,144.75 165.27,152.59 165.27,136.93 178.84,129.09" fill="#363E3C" stroke="#161A19" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="145.68,142.15 150.21,144.75 150.21,139.53 145.68,136.93" fill="#7E6B49" stroke="#413726" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="174.32,142.15 169.79,144.75 169.79,139.53 174.32,136.93" fill="#63543A" stroke="#413726" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="155.48,192.17 160,194.78 160,182.6 155.48,179.99" fill="#26201D" stroke="#4F433C" stroke-width="0.8" stroke-linejoin="round"/>
<polygon points="164.52,192.17 160,194.78 160,182.6 164.52,179.99" fill="#1D1816" stroke="#4F433C" stroke-width="0.8" stroke-linejoin="round"/>
<polygon points="160,177.38 164.52,179.99 160,182.6 155.48,179.99" fill="#463B34" stroke="#4F433C" stroke-width="0.8" stroke-linejoin="round"/>
<polygon points="155.48,179.99 160,182.6 160,179.12 155.48,176.51" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="164.52,179.99 160,182.6 160,179.12 164.52,176.51" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="160,173.9 164.52,176.51 160,179.12 155.48,176.51" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="209.73,169.55 220.28,175.64 220.28,104.3 209.73,98.21" fill="#26201D" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="232.33,168.68 220.28,175.64 220.28,104.3 232.33,97.34" fill="#1D1816" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="221.78,91.25 232.33,97.34 220.28,104.3 209.73,98.21" fill="#463B34" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="87.67,168.68 99.72,175.64 99.72,104.3 87.67,97.34" fill="#26201D" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="110.27,169.55 99.72,175.64 99.72,104.3 110.27,98.21" fill="#1D1816" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="98.22,91.25 110.27,98.21 99.72,104.3 87.67,97.34" fill="#463B34" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="218.02,175.21 220.28,176.51 220.28,105.17 218.02,103.87" fill="#63543A" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="223.29,174.77 220.28,176.51 220.28,105.17 223.29,103.43" fill="#413726" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="221.03,102.12 223.29,103.43 220.28,105.17 218.02,103.87" fill="#7E6B49" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="96.71,174.77 99.72,176.51 99.72,105.17 96.71,103.43" fill="#63543A" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="101.98,175.21 99.72,176.51 99.72,105.17 101.98,103.87" fill="#413726" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="98.97,102.12 101.98,103.87 99.72,105.17 96.71,103.43" fill="#7E6B49" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="81.64,97.34 160,142.58 160,132.14 81.64,86.9" fill="#26201D" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="238.36,97.34 160,142.58 160,132.14 238.36,86.9" fill="#1D1816" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="160,41.66 238.36,86.9 160,132.14 81.64,86.9" fill="#382F2A" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="87.67,97.77 153.97,136.06 153.97,133.44 87.67,95.16" fill="#63543A" stroke="none"/>
<polygon points="232.33,97.77 166.03,136.06 166.03,133.44 232.33,95.16" fill="#413726" stroke="none"/>
<polygon points="99.72,83.42 153.97,114.74 153.97,99.08 99.72,67.76" fill="#26201D" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="214.25,79.94 153.97,114.74 153.97,99.08 214.25,64.28" fill="#1D1816" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="160,32.96 214.25,64.28 153.97,99.08 99.72,67.76" fill="#463B34" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="107.26,84.29 112.53,87.33 112.53,79.5 107.26,76.46" fill="#363E3C" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="116.3,89.51 121.57,92.55 121.57,84.72 116.3,81.68" fill="#363E3C" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="125.34,94.73 130.62,97.77 130.62,89.94 125.34,86.9" fill="#363E3C" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="134.38,99.95 139.66,102.99 139.66,95.16 134.38,92.12" fill="#363E3C" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="143.42,105.17 148.7,108.21 148.7,100.38 143.42,97.34" fill="#363E3C" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="205.21,81.68 199.93,84.73 199.93,76.9 205.21,73.85" fill="#232928" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="196.17,86.9 190.89,89.95 190.89,82.12 196.17,79.07" fill="#232928" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="187.12,92.12 181.85,95.17 181.85,87.34 187.12,84.29" fill="#232928" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="178.08,97.34 172.81,100.39 172.81,92.56 178.08,89.51" fill="#232928" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="169.04,102.56 163.77,105.61 163.77,97.78 169.04,94.73" fill="#232928" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="128.36,63.41 160,81.68 160,72.98 128.36,54.71" fill="#26201D" stroke="#4F433C" stroke-width="0.95" stroke-linejoin="round"/>
<polygon points="191.64,63.41 160,81.68 160,72.98 191.64,54.71" fill="#1D1816" stroke="#4F433C" stroke-width="0.95" stroke-linejoin="round"/>
<polygon points="160,36.44 191.64,54.71 160,72.98 128.36,54.71" fill="#463B34" stroke="#4F433C" stroke-width="0.95" stroke-linejoin="round"/>
<polygon points="149.45,56.45 160,62.54 160,53.84 149.45,47.75" fill="#363E3C" stroke="#120F0D" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="170.55,56.45 160,62.54 160,53.84 170.55,47.75" fill="#232928" stroke="#120F0D" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="160,41.66 170.55,47.75 160,53.84 149.45,47.75" fill="#46504E" stroke="#120F0D" stroke-width="0.7" stroke-linejoin="round"/>
<line x1="212.74" y1="89.51" x2="212.74" y2="40.79" stroke="#6B5B51" stroke-width="2"/>
<polygon points="208.97,40.79 212.74,42.97 212.74,38.62 208.97,36.44" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="216.51,40.79 212.74,42.97 212.74,38.62 216.51,36.44" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="212.74,34.27 216.51,36.44 212.74,38.62 208.97,36.44" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<line x1="199.18" y1="97.34" x2="199.18" y2="59.06" stroke="#6B5B51" stroke-width="2"/>
<polygon points="195.41,59.06 199.18,61.24 199.18,56.89 195.41,54.71" fill="#63543A" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="202.95,59.06 199.18,61.24 199.18,56.89 202.95,54.71" fill="#413726" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="199.18,52.53 202.95,54.71 199.18,56.89 195.41,54.71" fill="#7E6B49" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="188.63,98.21 197.67,103.43 197.67,98.21 188.63,92.99" fill="#26201D" stroke="#4F433C" stroke-width="0.8" stroke-linejoin="round"/>
<polygon points="223.29,88.64 197.67,103.43 197.67,98.21 223.29,83.42" fill="#1D1816" stroke="#4F433C" stroke-width="0.8" stroke-linejoin="round"/>
<polygon points="214.25,78.2 223.29,83.42 197.67,98.21 188.63,92.99" fill="#382F2A" stroke="#4F433C" stroke-width="0.8" stroke-linejoin="round"/>
<line x1="81.64" y1="86.9" x2="160" y2="132.14" stroke="#6B5B51" stroke-width="0.95"/>
<line x1="238.36" y1="86.9" x2="160" y2="132.14" stroke="#6B5B51" stroke-width="0.95"/>
<line x1="81.64" y1="86.9" x2="160" y2="41.66" stroke="#6B5B51" stroke-width="0.95"/>
<polygon points="92.19,65.43 95.39,68.63 92.19,71.83 88.99,68.63" fill="#63543A"/>
<polygon points="227.81,131.55 231.01,134.75 227.81,137.95 224.61,134.75" fill="#363E3C"/>
<polygon points="158.49,18.45 161.69,21.65 158.49,24.85 155.29,21.65" fill="#363E3C"/>
<polygon points="169.04,179.4 172.24,182.6 169.04,185.8 165.84,182.6" fill="#63543A"/>
</svg>
            </Frame>
            <Vector name="TickTL" x={6} y={6} w={14} h={14} d="M0 14 L0 0 L14 0" stroke="#F2B84B" strokeWidth={1.5} />
<Vector name="TickTR" x={386} y={6} w={14} h={14} d="M0 0 L14 0 L14 14" stroke="#F2B84B" strokeWidth={1.5} />
<Vector name="TickBL" x={6} y={282} w={14} h={14} d="M0 0 L0 14 L14 14" stroke="#F2B84B" strokeWidth={1.5} />
<Vector name="TickBR" x={386} y={282} w={14} h={14} d="M0 14 L14 14 L14 0" stroke="#F2B84B" strokeWidth={1.5} />
            <Frame name="Rail5" x={12} y={66} w={38} h={14} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#4F433C" /><Text size={9} font="Space Mono" weight="bold" color="#9E9086">L5</Text><Rectangle w={10} h={1} bg="#4F433C" opacity={0.45} /></Frame>
<Frame name="RailR5" x={374} y={71} w={20} h={4} flex="row" gap={3} items="center" justify="end"><Rectangle w={10} h={1} bg="#4F433C" opacity={0.45} /><Rectangle w={4} h={4} bg="#4F433C" /></Frame>
<Frame name="Rail4" x={12} y={104} w={38} h={14} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#4F433C" /><Text size={9} font="Space Mono" weight="bold" color="#9E9086">L4</Text><Rectangle w={10} h={1} bg="#4F433C" opacity={0.45} /></Frame>
<Frame name="RailR4" x={374} y={109} w={20} h={4} flex="row" gap={3} items="center" justify="end"><Rectangle w={10} h={1} bg="#4F433C" opacity={0.45} /><Rectangle w={4} h={4} bg="#4F433C" /></Frame>
<Frame name="Rail3" x={12} y={142} w={38} h={14} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#4F433C" /><Text size={9} font="Space Mono" weight="bold" color="#9E9086">L3</Text><Rectangle w={10} h={1} bg="#4F433C" opacity={0.45} /></Frame>
<Frame name="RailR3" x={374} y={147} w={20} h={4} flex="row" gap={3} items="center" justify="end"><Rectangle w={10} h={1} bg="#4F433C" opacity={0.45} /><Rectangle w={4} h={4} bg="#4F433C" /></Frame>
<Frame name="Rail2" x={12} y={180} w={38} h={14} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#4F433C" /><Text size={9} font="Space Mono" weight="bold" color="#9E9086">L2</Text><Rectangle w={10} h={1} bg="#4F433C" opacity={0.45} /></Frame>
<Frame name="RailR2" x={374} y={185} w={20} h={4} flex="row" gap={3} items="center" justify="end"><Rectangle w={10} h={1} bg="#4F433C" opacity={0.45} /><Rectangle w={4} h={4} bg="#4F433C" /></Frame>
<Frame name="Rail1" x={12} y={218} w={38} h={14} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#F2B84B" /><Text size={9} font="Space Mono" weight="bold" color="#9E9086">L1</Text><Rectangle w={10} h={1} bg="#4F433C" opacity={0.45} /></Frame>
<Frame name="RailR1" x={374} y={223} w={20} h={4} flex="row" gap={3} items="center" justify="end"><Rectangle w={10} h={1} bg="#4F433C" opacity={0.45} /><Rectangle w={4} h={4} bg="#F2B84B" /></Frame>
            <Text x={18} y={13} size={8.5} font="IBM Plex Mono" color="#9E9086">ELEV 30°  AZ 45°</Text>
            <Frame name="S1_RigState" x={290} y={11} px={5} py={2} bg="#261A14" stroke="#D9623B" strokeWidth={1} flex="row" gap={4} items="center">
              <Rectangle w={4} h={4} bg="#D9623B" />
              <Text size={8} font="Space Mono" weight="bold" color="#D9623B">RIG: STANDBY</Text>
            </Frame>
            <Text x={18} y={279} size={8.5} font="Space Mono" color="#9E9086">STACK: 0/5 ARMED</Text>
            <Text x={296} y={279} size={8.5} font="IBM Plex Mono" color="#9E9086">PRE-FLIGHT SIM</Text>
          </Frame>

          <Frame name="S1_StackHeader" w="fill" h={16} flex="row" justify="between" items="center" pt={2}>
            <Text size={9.5} font="Space Mono" weight="bold" letterSpacing={0.6} color="#C7B9AE">TOWER STACK SLOTS</Text>
            <Text size={9} font="Space Mono" weight="bold" color="#F2B84B">[0/5] ARMED</Text>
          </Frame>

          <Frame name="S1_StackList" w="fill" flex="col" gap={5}>
            <Frame name="StackLayer1" w="fill" h={29} bg="#181412" stroke="#382F2A" strokeWidth={1} rounded={2} flex="row" items="center" justify="between" pr={8} overflow="hidden"><Frame name="SL1Left" flex="row" gap={8} items="center" h="fill"><Rectangle name="SL1Bar" w={3} h={29} bg="#F2B84B" /><Text size={10} font="Space Mono" weight="bold" color="#F2B84B">[1]</Text><Text size={10} font="Space Grotesk" weight="bold" letterSpacing={0.5} color="#F2ECE1">CHASSIS</Text><Text size={9} font="IBM Plex Mono" color="#9E9086">antico.exe + win svc</Text></Frame><Frame name="SL1Badge" px={6} py={2} bg="#261F14" rounded={1} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#F2B84B" /><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.4} color="#F2B84B">QUEUED</Text></Frame></Frame>
<Frame name="StackLayer2" w="fill" h={29} bg="#181412" stroke="#382F2A" strokeWidth={1} rounded={2} flex="row" items="center" justify="between" pr={8} overflow="hidden"><Frame name="SL2Left" flex="row" gap={8} items="center" h="fill"><Rectangle name="SL2Bar" w={3} h={29} bg="#4F433C" /><Text size={10} font="Space Mono" weight="bold" color="#F2B84B">[2]</Text><Text size={10} font="Space Grotesk" weight="bold" letterSpacing={0.5} color="#C7B9AE">KEY CORE</Text><Text size={9} font="IBM Plex Mono" color="#9E9086">256-bit CSPRNG token</Text></Frame><Frame name="SL2Badge" px={6} py={2} bg="#1D1916" rounded={1} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#9E9086" /><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.4} color="#9E9086">QUEUED</Text></Frame></Frame>
<Frame name="StackLayer3" w="fill" h={29} bg="#181412" stroke="#382F2A" strokeWidth={1} rounded={2} flex="row" items="center" justify="between" pr={8} overflow="hidden"><Frame name="SL3Left" flex="row" gap={8} items="center" h="fill"><Rectangle name="SL3Bar" w={3} h={29} bg="#4F433C" /><Text size={10} font="Space Mono" weight="bold" color="#F2B84B">[3]</Text><Text size={10} font="Space Grotesk" weight="bold" letterSpacing={0.5} color="#C7B9AE">ACL SHIELD</Text><Text size={9} font="IBM Plex Mono" color="#9E9086">tailnet identity gate</Text></Frame><Frame name="SL3Badge" px={6} py={2} bg="#1D1916" rounded={1} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#9E9086" /><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.4} color="#9E9086">QUEUED</Text></Frame></Frame>
<Frame name="StackLayer4" w="fill" h={29} bg="#181412" stroke="#382F2A" strokeWidth={1} rounded={2} flex="row" items="center" justify="between" pr={8} overflow="hidden"><Frame name="SL4Left" flex="row" gap={8} items="center" h="fill"><Rectangle name="SL4Bar" w={3} h={29} bg="#4F433C" /><Text size={10} font="Space Mono" weight="bold" color="#F2B84B">[4]</Text><Text size={10} font="Space Grotesk" weight="bold" letterSpacing={0.5} color="#C7B9AE">WG ANTENNA</Text><Text size={9} font="IBM Plex Mono" color="#9E9086">spain-1.ts.net bind</Text></Frame><Frame name="SL4Badge" px={6} py={2} bg="#1D1916" rounded={1} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#9E9086" /><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.4} color="#9E9086">QUEUED</Text></Frame></Frame>
<Frame name="StackLayer5" w="fill" h={29} bg="#181412" stroke="#382F2A" strokeWidth={1} rounded={2} flex="row" items="center" justify="between" pr={8} overflow="hidden"><Frame name="SL5Left" flex="row" gap={8} items="center" h="fill"><Rectangle name="SL5Bar" w={3} h={29} bg="#4F433C" /><Text size={10} font="Space Mono" weight="bold" color="#F2B84B">[5]</Text><Text size={10} font="Space Grotesk" weight="bold" letterSpacing={0.5} color="#C7B9AE">IGNITION</Text><Text size={9} font="IBM Plex Mono" color="#9E9086">/healthz probe arm</Text></Frame><Frame name="SL5Badge" px={6} py={2} bg="#1D1916" rounded={1} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#9E9086" /><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.4} color="#9E9086">OFFLINE</Text></Frame></Frame>
          </Frame>
        </Frame>

        <Frame name="S1_RightBay" w={440} h={552} flex="col" gap={10}>
          <Frame name="S1_ClassSection" w="fill" flex="col" gap={6}>
            <Frame name="S1_ClassHeader" w="fill" h={16} flex="row" justify="between" items="center">
              <Text size={10} font="Space Mono" weight="bold" letterSpacing={0.6} color="#C7B9AE">CHASSIS CLASS</Text>
              <Text size={9} font="IBM Plex Mono" color="#9E9086">CHOOSE RIG PROFILE</Text>
            </Frame>
            <Frame name="S1_ClassRow" w="fill" h={136} flex="row" gap={8}>
              <Frame name="Class_SCOUT" grow={1} h={136} bg="#292117" stroke="#F2B84B" strokeWidth={2} rounded={2} overflow="hidden" flex="col"><Rectangle name="SCOUTTopBar" w="fill" h={3} bg="#F2B84B" /><Frame name="SCOUTBody" w="fill" grow={1} pt={10} px={10} pb={9} flex="col" justify="between"><Frame name="SCOUTTop" w="fill" flex="row" justify="between" items="start"><Frame name="SCOUTIconBox" w={30} h={30} bg="#14110F" stroke="#F2B84B" strokeWidth={1} rounded={2} justify="center" items="center"><Vector name="SCOUTIcon" w={16} h={16} d="M8 1.5 L14 4 L14 8.5 C14 11.8 11.2 13.8 8 14.8 C4.8 13.8 2 11.8 2 8.5 L2 4 Z M8 5.5 L8 10.5 M5.5 8 L10.5 8" stroke="#F2B84B" strokeWidth={1.6} /></Frame><Frame name="SCOUTEq" px={5} py={2} bg="#F2B84B" rounded={1}><Text size={7.5} font="Space Mono" weight="bold" letterSpacing={0.4} color="#181412">ACTIVE</Text></Frame></Frame><Frame name="SCOUTLabels" w="fill" flex="col" gap={2}><Text size={15} font="Space Grotesk" weight="bold" letterSpacing={0.2} color="#F2ECE1">SCOUT</Text><Text w="fill" size={9.5} font="IBM Plex Mono" color="#C7B9AE">Scoped C:\work</Text></Frame><Frame name="SCOUTFoot" w="fill" pt={5} strokeWeights={{ top: 1, right: 0, bottom: 0, left: 0 }} stroke="#382F2A" flex="row" justify="between" items="center"><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.3} color="#F2B84B">SAFE DEFAULT</Text><Rectangle w={5} h={5} bg="#F2B84B" stroke="#F2B84B" strokeWidth={1} /></Frame></Frame></Frame>
              <Frame name="Class_COMMANDER" grow={1} h={136} bg="#221D19" stroke="#382F2A" strokeWidth={1} rounded={2} overflow="hidden" flex="col"><Rectangle name="COMMANDERTopBar" w="fill" h={2} bg="#4F433C" /><Frame name="COMMANDERBody" w="fill" grow={1} pt={10} px={10} pb={9} flex="col" justify="between"><Frame name="COMMANDERTop" w="fill" flex="row" justify="between" items="start"><Frame name="COMMANDERIconBox" w={30} h={30} bg="#14110F" stroke="#4F433C" strokeWidth={1} rounded={2} justify="center" items="center"><Vector name="COMMANDERIcon" w={16} h={16} d="M2 11 L8 3 L14 11 M4.5 13 L8 8.5 L11.5 13" stroke="#C7B9AE" strokeWidth={1.6} /></Frame><Text size={8} font="IBM Plex Mono" color="#9E9086">OPT</Text></Frame><Frame name="COMMANDERLabels" w="fill" flex="col" gap={2}><Text size={12.5} font="Space Grotesk" weight="bold" letterSpacing={0.2} color="#C7B9AE">COMMANDER</Text><Text w="fill" size={9.5} font="IBM Plex Mono" color="#9E9086">Arbitrary paths</Text></Frame><Frame name="COMMANDERFoot" w="fill" pt={5} strokeWeights={{ top: 1, right: 0, bottom: 0, left: 0 }} stroke="#382F2A" flex="row" justify="between" items="center"><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.3} color="#9E9086">FULL ACCESS</Text><Rectangle w={5} h={5} bg="transparent" stroke="#4F433C" strokeWidth={1} /></Frame></Frame></Frame>
              <Frame name="Class_GHOST" grow={1} h={136} bg="#221D19" stroke="#382F2A" strokeWidth={1} rounded={2} overflow="hidden" flex="col"><Rectangle name="GHOSTTopBar" w="fill" h={2} bg="#4F433C" /><Frame name="GHOSTBody" w="fill" grow={1} pt={10} px={10} pb={9} flex="col" justify="between"><Frame name="GHOSTTop" w="fill" flex="row" justify="between" items="start"><Frame name="GHOSTIconBox" w={30} h={30} bg="#14110F" stroke="#4F433C" strokeWidth={1} rounded={2} justify="center" items="center"><Vector name="GHOSTIcon" w={16} h={16} d="M8 2 L14 8 L8 14 L2 8 Z M8 6 L10 8 L8 10 L6 8 Z" stroke="#C7B9AE" strokeWidth={1.6} /></Frame><Text size={8} font="IBM Plex Mono" color="#9E9086">OPT</Text></Frame><Frame name="GHOSTLabels" w="fill" flex="col" gap={2}><Text size={15} font="Space Grotesk" weight="bold" letterSpacing={0.2} color="#C7B9AE">GHOST</Text><Text w="fill" size={9.5} font="IBM Plex Mono" color="#9E9086">Tagged peer only</Text></Frame><Frame name="GHOSTFoot" w="fill" pt={5} strokeWeights={{ top: 1, right: 0, bottom: 0, left: 0 }} stroke="#382F2A" flex="row" justify="between" items="center"><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.3} color="#9E9086">READ / RELAY</Text><Rectangle w={5} h={5} bg="transparent" stroke="#4F433C" strokeWidth={1} /></Frame></Frame></Frame>
            </Frame>
          </Frame>

          <Frame name="S1_StatsBay" w="fill" bg="#221D19" stroke="#382F2A" strokeWidth={1} rounded={2} p={12} flex="col" gap={9}>
            <Frame name="S1_StatsHeader" w="fill" flex="row" justify="between" items="center" pb={2} strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }} stroke="#382F2A">
              <Text size={10} font="Space Mono" weight="bold" letterSpacing={0.6} color="#C7B9AE">UNIT STATS</Text>
              <Text size={9.5} font="Space Mono" weight="bold" color="#F2B84B">PROFILE: SCOUT</Text>
            </Frame>
            <Frame name="Stat_CONTAINMENT" w="fill" h={22} flex="row" gap={10} items="center"><Text w={98} size={10} font="Space Mono" weight="bold" letterSpacing={0.4} color="#C7B9AE">CONTAINMENT</Text><Frame name="TrackWrap_CONTAINMENT" grow={1} h={16} bg="#14110F" stroke="#382F2A" strokeWidth={1} px={2} justify="center"><Frame name="SegBar" w="fill" h={10} flex="row" gap={2} items="center"><Rectangle name="Seg0" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg1" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg2" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg3" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg4" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg5" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg6" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg7" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg8" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg9" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg10" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg11" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg12" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg13" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg14" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg15" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg16" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg17" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg18" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg19" grow={1} h={10} bg="#2A231F" /></Frame></Frame><Text w={50} size={11} font="Space Mono" weight="bold" color="#34BFA3" textAlign="right">96</Text></Frame>
            <Frame name="Stat_TOOLKIT" w="fill" h={22} flex="row" gap={10} items="center"><Text w={98} size={10} font="Space Mono" weight="bold" letterSpacing={0.4} color="#C7B9AE">TOOLKIT</Text><Frame name="TrackWrap_TOOLKIT" grow={1} h={16} bg="#14110F" stroke="#382F2A" strokeWidth={1} px={2} justify="center"><Frame name="SegBar" w="fill" h={10} flex="row" gap={2} items="center"><Rectangle name="Seg0" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg1" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg2" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg3" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg4" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg5" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg6" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg7" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg8" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg9" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg10" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg11" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg12" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg13" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg14" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg15" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg16" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg17" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg18" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg19" grow={1} h={10} bg="#F2B84B" /></Frame></Frame><Text w={50} size={11} font="Space Mono" weight="bold" color="#F2B84B" textAlign="right">30/30</Text></Frame>
            <Frame name="Stat_ACARMOR" w="fill" h={22} flex="row" gap={10} items="center"><Text w={98} size={10} font="Space Mono" weight="bold" letterSpacing={0.4} color="#C7B9AE">AC ARMOR</Text><Frame name="TrackWrap_ACARMOR" grow={1} h={16} bg="#14110F" stroke="#382F2A" strokeWidth={1} px={2} justify="center"><Frame name="SegBar" w="fill" h={10} flex="row" gap={2} items="center"><Rectangle name="Seg0" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg1" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg2" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg3" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg4" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg5" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg6" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg7" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg8" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg9" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg10" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg11" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg12" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg13" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg14" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg15" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg16" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg17" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg18" grow={1} h={10} bg="#34BFA3" /><Rectangle name="Seg19" grow={1} h={10} bg="#34BFA3" /></Frame></Frame><Text w={50} size={11} font="Space Mono" weight="bold" color="#34BFA3" textAlign="right">100</Text></Frame>
            <Frame name="Stat_MESHSPEED" w="fill" h={22} flex="row" gap={10} items="center"><Text w={98} size={10} font="Space Mono" weight="bold" letterSpacing={0.4} color="#C7B9AE">MESH SPEED</Text><Frame name="TrackWrap_MESHSPEED" grow={1} h={16} bg="#14110F" stroke="#382F2A" strokeWidth={1} px={2} justify="center"><Frame name="SegBar" w="fill" h={10} flex="row" gap={2} items="center"><Rectangle name="Seg0" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg1" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg2" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg3" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg4" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg5" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg6" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg7" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg8" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg9" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg10" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg11" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg12" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg13" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg14" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg15" grow={1} h={10} bg="#F2B84B" /><Rectangle name="Seg16" grow={1} h={10} bg="#2A231F" /><Rectangle name="Seg17" grow={1} h={10} bg="#2A231F" /><Rectangle name="Seg18" grow={1} h={10} bg="#2A231F" /><Rectangle name="Seg19" grow={1} h={10} bg="#2A231F" /></Frame></Frame><Text w={50} size={11} font="Space Mono" weight="bold" color="#F2B84B" textAlign="right">214ms</Text></Frame>
            <Frame name="S1_StatsMeta" w="fill" pt={3} strokeWeights={{ top: 1, right: 0, bottom: 0, left: 0 }} stroke="#382F2A" flex="row" justify="between" items="center">
              <Text size={8.5} font="IBM Plex Mono" color="#9E9086">SANDBOX: STRICT  ·  SHELL: PWSH</Text>
              <Text size={8.5} font="IBM Plex Mono" color="#9E9086">CRT: STATIC  ·  NO DEPS</Text>
            </Frame>
          </Frame>

          <Frame name="S1_NodeBay" w="fill" bg="#221D19" stroke="#382F2A" strokeWidth={1} rounded={2} p={12} flex="col" gap={8}>
            <Frame name="S1_NodeHeader" w="fill" flex="row" justify="between" items="center">
              <Text size={10} font="Space Mono" weight="bold" letterSpacing={0.6} color="#C7B9AE">NODE ID</Text>
              <Text size={8.5} font="IBM Plex Mono" color="#9E9086">TAILNET HOSTNAME</Text>
            </Frame>
            <Frame name="S1_NodeInput" w="fill" h={38} bg="#14110F" stroke="#4F433C" strokeWidth={1} rounded={2} px={12} flex="row" justify="between" items="center">
              <Frame name="S1_InputLeft" flex="row" gap={8} items="center">
                <Text size={13} font="Space Mono" weight="bold" color="#F2B84B">&gt;</Text>
                <Text size={14} font="Space Mono" weight="bold" letterSpacing={0.8} color="#F2ECE1">SPAIN-1</Text>
                <Rectangle name="Cursor" w={7} h={15} bg="#F2B84B" />
              </Frame>
              <Text size={11} font="IBM Plex Mono" color="#9E9086">.ts.net</Text>
            </Frame>
            <Frame name="S1_NodeMeta" w="fill" flex="row" justify="between" items="center">
              <Text size={9} font="IBM Plex Mono" color="#C7B9AE">OWNER: <Span color="#F2ECE1">master@tailnet</Span></Text>
              <Text size={9} font="IBM Plex Mono" color="#C7B9AE">BIND: <Span color="#F2ECE1">127.0.0.1:8765</Span></Text>
            </Frame>
          </Frame>

          <Frame name="S1_DeployFooter" w="fill" grow={1} flex="col" justify="end" gap={6}>
            <Frame name="S1_DeployBevel" w="fill" h={54} bg="#9E711E" rounded={2} pb={4}>
              <Frame name="S1_DeployBtn" w="fill" h={50} bg="#F2B84B" rounded={2} px={16} flex="row" justify="between" items="center">
                <Frame name="S1_BtnLeft" flex="row" gap={10} items="center">
                  <Frame name="S1_BtnPip" w={10} h={10} bg="#181412" justify="center" items="center">
                    <Rectangle w={4} h={4} bg="#F2B84B" />
                  </Frame>
                  <Text size={16} font="Space Grotesk" weight="bold" letterSpacing={1.2} color="#181412">DEPLOY UNIT</Text>
                </Frame>
                <Frame name="S1_BtnRight" flex="row" gap={10} items="center">
                  <Vector name="DeployArrow" w={14} h={14} d="M2 7 L11 7 M7 3 L11 7 L7 11" stroke="#181412" strokeWidth={2.2} />
                  <Frame name="S1_Keycap" px={6} py={3} bg="#181412" rounded={1}>
                    <Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.5} color="#F2B84B">ENTER</Text>
                  </Frame>
                </Frame>
              </Frame>
            </Frame>
            <Frame name="S1_FooterMeta" w="fill" flex="row" justify="between" items="center">
              <Text size={8.5} font="IBM Plex Mono" color="#9E9086">C:\Program Files\Antico\antico.exe</Text>
              <Text size={8.5} font="IBM Plex Mono" color="#9E9086">6.0 MB PAYLOAD  ·  ZLIB 2.4 MB</Text>
            </Frame>
          </Frame>
        </Frame>
      </Frame>
    </Frame>

    <Frame name="Screen02_Cleared" w={920} h={620} bg="#181412" stroke="#2B5C51" strokeWidth={1} rounded={3} overflow="hidden" flex="col">
      <Frame name="S2_Titlebar" w={920} h={36} bg="#1E1916" strokeWeights={{ top: 0, right: 0, bottom: 1, left: 0 }} stroke="#2B5C51" px={14} flex="row" justify="between" items="center">
        <Frame name="S2_TitleLeft" flex="row" gap={9} items="center">
          <Frame name="S2_Mark" w={12} h={12} bg="#34BFA3" justify="center" items="center">
            <Rectangle w={4} h={4} bg="#181412" />
          </Frame>
          <Text size={13} font="Geist Pixel" color="#F2ECE1" letterSpacing={0.5}>FORGE</Text>
          <Text size={11} font="Space Mono" color="#9E9086">//</Text>
          <Text size={11} font="Space Mono" weight="bold" color="#34BFA3">SPAIN-1</Text>
          <Rectangle w={1} h={14} bg="#2B5C51" />
          <Text size={10} font="IBM Plex Mono" color="#C7B9AE">02 // SECTOR CLEARED</Text>
        </Frame>
        <Frame name="S2_TitleRight" flex="row" gap={16} items="center">
          <Frame name="S2_Steps" flex="row" gap={12} items="center">
            <Frame name="Step01" flex="row" gap={5} items="center"><Rectangle name="Pip01" w={7} h={7} bg="#34BFA3" stroke="#34BFA3" strokeWidth={1} /><Text size={9} font="Space Mono" weight="bold" letterSpacing={0.5} color="#34BFA3">01 LOADOUT</Text></Frame>
<Frame name="Step02" flex="row" gap={5} items="center"><Rectangle name="Pip02" w={7} h={7} bg="#34BFA3" stroke="#34BFA3" strokeWidth={1} /><Text size={9} font="Space Mono" weight="bold" letterSpacing={0.5} color="#34BFA3">02 DEPLOY</Text></Frame>
<Frame name="Step03" flex="row" gap={5} items="center"><Rectangle name="Pip03" w={7} h={7} bg="#34BFA3" stroke="#34BFA3" strokeWidth={1} /><Text size={9} font="Space Mono" weight="bold" letterSpacing={0.5} color="#34BFA3">03 IGNITE</Text></Frame>
          </Frame>
          <Frame name="WindowControls" flex="row" gap={4} items="center"><Frame name="WinMin" w={24} h={24} bg="#181412" stroke="#382F2A" strokeWidth={1} rounded={1} justify="center" items="center"><Vector name="MinGlyph" w={8} h={2} d="M0 1 L8 1" stroke="#C7B9AE" strokeWidth={1.2} /></Frame><Frame name="WinMax" w={24} h={24} bg="#181412" stroke="#382F2A" strokeWidth={1} rounded={1} justify="center" items="center"><Vector name="MaxGlyph" w={8} h={8} d="M0.5 0.5 L7.5 0.5 L7.5 7.5 L0.5 7.5 Z" stroke="#C7B9AE" strokeWidth={1.2} /></Frame><Frame name="WinClose" w={24} h={24} bg="#261B18" stroke="#59352B" strokeWidth={1} rounded={1} justify="center" items="center"><Vector name="CloseGlyph" w={8} h={8} d="M1 1 L7 7 M7 1 L1 7" stroke="#D9623B" strokeWidth={1.3} /></Frame></Frame>
        </Frame>
      </Frame>

      <Frame name="S2_Body" w={920} h={584} p={16} flex="row" gap={16}>
        <Frame name="S2_LeftBay" w={432} h={552} bg="#221D19" stroke="#2B5C51" strokeWidth={1} rounded={2} p={12} flex="col" gap={8}>
          <Frame name="S2_BayHeader" w="fill" h={22} flex="row" justify="between" items="center">
            <Text size={10} font="Space Mono" weight="bold" letterSpacing={0.6} color="#C7B9AE">BAY-01 // REACTOR ONLINE</Text>
            <Frame name="S2_OnlineBadge" px={7} py={3} bg="#122622" stroke="#34BFA3" strokeWidth={1} rounded={1} flex="row" gap={5} items="center">
              <Rectangle w={4} h={4} bg="#34BFA3" />
              <Text size={9.5} font="Space Mono" weight="bold" letterSpacing={0.5} color="#34BFA3">[5/5] ONLINE</Text>
            </Frame>
          </Frame>

          <Frame name="S2_Viewport" w={406} h={302} bg="#101614" stroke="#2B5C51" strokeWidth={1} rounded={1} overflow="hidden">
            <Rectangle name="GridH44" x={12} y={44} w={382} h={1} bg="#1A2B26" opacity={0.6} />
<Rectangle name="GridH88" x={12} y={88} w={382} h={1} bg="#1A2B26" opacity={0.6} />
<Rectangle name="GridH132" x={12} y={132} w={382} h={1} bg="#1A2B26" opacity={0.6} />
<Rectangle name="GridH176" x={12} y={176} w={382} h={1} bg="#1A2B26" opacity={0.6} />
<Rectangle name="GridH220" x={12} y={220} w={382} h={1} bg="#1A2B26" opacity={0.6} />
<Rectangle name="GridH264" x={12} y={264} w={382} h={1} bg="#1A2B26" opacity={0.6} />
<Rectangle name="GridV52" x={52} y={12} w={1} h={278} bg="#1A2B26" opacity={0.6} />
<Rectangle name="GridV104" x={104} y={12} w={1} h={278} bg="#1A2B26" opacity={0.6} />
<Rectangle name="GridV156" x={156} y={12} w={1} h={278} bg="#1A2B26" opacity={0.6} />
<Rectangle name="GridV208" x={208} y={12} w={1} h={278} bg="#1A2B26" opacity={0.6} />
<Rectangle name="GridV260" x={260} y={12} w={1} h={278} bg="#1A2B26" opacity={0.6} />
<Rectangle name="GridV312" x={312} y={12} w={1} h={278} bg="#1A2B26" opacity={0.6} />
<Rectangle name="GridV364" x={364} y={12} w={1} h={278} bg="#1A2B26" opacity={0.6} />
            <Frame name="S2_IsoWrap" x={67} y={24} w={272} h={255}>
              <svg viewBox="0 0 320 300" width="272" height="255">
<polygon points="160,179.12 259.45,236.54 160,293.96 60.55,236.54" fill="#0E0B0A" fill-opacity="0.45" stroke="none"/>
<line x1="160" y1="137.36" x2="292.61" y2="213.92" stroke="#4F433C" stroke-width="0.7" stroke-dasharray="3 4" stroke-opacity="0.45"/>
<line x1="292.61" y1="213.92" x2="160" y2="290.48" stroke="#4F433C" stroke-width="0.7" stroke-dasharray="3 4" stroke-opacity="0.45"/>
<line x1="160" y1="290.48" x2="27.39" y2="213.92" stroke="#4F433C" stroke-width="0.7" stroke-dasharray="3 4" stroke-opacity="0.45"/>
<line x1="27.39" y1="213.92" x2="160" y2="137.36" stroke="#4F433C" stroke-width="0.7" stroke-dasharray="3 4" stroke-opacity="0.45"/>
<polygon points="57.53,222.62 160,281.78 160,271.34 57.53,212.18" fill="#1A1513" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="262.47,222.62 160,281.78 160,271.34 262.47,212.18" fill="#14100E" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="160,153.02 262.47,212.18 160,271.34 57.53,212.18" fill="#26201D" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="68.08,224.36 83.15,233.06 83.15,230.45 68.08,221.75" fill="#34BFA3" fill-opacity="0.85" stroke="none"/>
<polygon points="251.92,224.36 236.85,233.06 236.85,230.45 251.92,221.75" fill="#1D7F6B" fill-opacity="0.85" stroke="none"/>
<polygon points="101.23,243.5 116.3,252.2 116.3,249.59 101.23,240.89" fill="#34BFA3" fill-opacity="0.85" stroke="none"/>
<polygon points="218.77,243.5 203.7,252.2 203.7,249.59 218.77,240.89" fill="#1D7F6B" fill-opacity="0.85" stroke="none"/>
<polygon points="134.38,262.64 149.45,271.34 149.45,268.73 134.38,260.03" fill="#34BFA3" fill-opacity="0.85" stroke="none"/>
<polygon points="185.62,262.64 170.55,271.34 170.55,268.73 185.62,260.03" fill="#1D7F6B" fill-opacity="0.85" stroke="none"/>
<polygon points="36.44,212.18 160,283.52 160,271.34 36.44,200" fill="#26201D" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="283.56,212.18 160,283.52 160,271.34 283.56,200" fill="#1D1816" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="160,128.66 283.56,200 160,271.34 36.44,200" fill="#2D2622" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<line x1="172.06" y1="137.36" x2="51.5" y2="206.96" stroke="#3F352F" stroke-width="0.65"/>
<line x1="147.94" y1="137.36" x2="268.5" y2="206.96" stroke="#3F352F" stroke-width="0.65"/>
<line x1="184.11" y1="144.32" x2="63.56" y2="213.92" stroke="#3F352F" stroke-width="0.65"/>
<line x1="135.89" y1="144.32" x2="256.44" y2="213.92" stroke="#3F352F" stroke-width="0.65"/>
<line x1="196.17" y1="151.28" x2="75.61" y2="220.88" stroke="#3F352F" stroke-width="0.65"/>
<line x1="123.83" y1="151.28" x2="244.39" y2="220.88" stroke="#3F352F" stroke-width="0.65"/>
<line x1="208.22" y1="158.24" x2="87.67" y2="227.84" stroke="#3F352F" stroke-width="0.65"/>
<line x1="111.78" y1="158.24" x2="232.33" y2="227.84" stroke="#3F352F" stroke-width="0.65"/>
<line x1="220.28" y1="165.2" x2="99.72" y2="234.8" stroke="#3F352F" stroke-width="0.65"/>
<line x1="99.72" y1="165.2" x2="220.28" y2="234.8" stroke="#3F352F" stroke-width="0.65"/>
<line x1="232.33" y1="172.16" x2="111.78" y2="241.76" stroke="#3F352F" stroke-width="0.65"/>
<line x1="87.67" y1="172.16" x2="208.22" y2="241.76" stroke="#3F352F" stroke-width="0.65"/>
<line x1="244.39" y1="179.12" x2="123.83" y2="248.72" stroke="#3F352F" stroke-width="0.65"/>
<line x1="75.61" y1="179.12" x2="196.17" y2="248.72" stroke="#3F352F" stroke-width="0.65"/>
<line x1="256.44" y1="186.08" x2="135.89" y2="255.68" stroke="#3F352F" stroke-width="0.65"/>
<line x1="63.56" y1="186.08" x2="184.11" y2="255.68" stroke="#3F352F" stroke-width="0.65"/>
<line x1="268.5" y1="193.04" x2="147.94" y2="262.64" stroke="#3F352F" stroke-width="0.65"/>
<line x1="51.5" y1="193.04" x2="172.06" y2="262.64" stroke="#3F352F" stroke-width="0.65"/>
<line x1="45.48" y1="200" x2="160" y2="266.12" stroke="#6B5B51" stroke-width="0.8"/>
<line x1="274.52" y1="200" x2="160" y2="266.12" stroke="#6B5B51" stroke-width="0.8"/>
<polygon points="80.14,218.27 128.36,246.11 123.83,248.72 75.61,220.88" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="239.86,218.27 244.39,220.88 196.17,248.72 191.64,246.11" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="150.96,133.88 160,139.1 160,130.4 150.96,125.18" fill="#26201D" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="169.04,133.88 160,139.1 160,130.4 169.04,125.18" fill="#1D1816" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="160,119.96 169.04,125.18 160,130.4 150.96,125.18" fill="#463B34" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="154.73,125.18 160,128.23 160,124.75 154.73,121.7" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="165.27,125.18 160,128.23 160,124.75 165.27,121.7" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="160,118.65 165.27,121.7 160,124.75 154.73,121.7" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="265.48,200 274.52,205.22 274.52,196.52 265.48,191.3" fill="#26201D" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="283.56,200 274.52,205.22 274.52,196.52 283.56,191.3" fill="#1D1816" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="274.52,186.08 283.56,191.3 274.52,196.52 265.48,191.3" fill="#463B34" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="269.25,191.3 274.52,194.34 274.52,190.86 269.25,187.82" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="279.8,191.3 274.52,194.34 274.52,190.86 279.8,187.82" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="274.52,184.78 279.8,187.82 274.52,190.86 269.25,187.82" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="36.44,200 45.48,205.22 45.48,196.52 36.44,191.3" fill="#26201D" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="54.52,200 45.48,205.22 45.48,196.52 54.52,191.3" fill="#1D1816" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="45.48,186.08 54.52,191.3 45.48,196.52 36.44,191.3" fill="#463B34" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="40.2,191.3 45.48,194.34 45.48,190.86 40.2,187.82" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="50.75,191.3 45.48,194.34 45.48,190.86 50.75,187.82" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="45.48,184.78 50.75,187.82 45.48,190.86 40.2,187.82" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="150.96,266.12 160,271.34 160,262.64 150.96,257.42" fill="#26201D" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="169.04,266.12 160,271.34 160,262.64 169.04,257.42" fill="#1D1816" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="160,252.2 169.04,257.42 160,262.64 150.96,257.42" fill="#463B34" stroke="#4F433C" stroke-width="0.85" stroke-linejoin="round"/>
<polygon points="154.73,257.42 160,260.47 160,256.99 154.73,253.94" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="165.27,257.42 160,260.47 160,256.99 165.27,253.94" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="160,250.89 165.27,253.94 160,256.99 154.73,253.94" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="81.64,200 160,245.24 160,226.1 81.64,180.86" fill="#26201D" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="238.36,200 160,245.24 160,226.1 238.36,180.86" fill="#1D1816" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="160,135.62 238.36,180.86 160,226.1 81.64,180.86" fill="#382F2A" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="72.6,200 160,250.46 160,243.5 72.6,193.04" fill="#221C19" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="247.4,200 160,250.46 160,243.5 247.4,193.04" fill="#191412" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="160,142.58 247.4,193.04 160,243.5 72.6,193.04" fill="#382F2A" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<line x1="93.7" y1="196.96" x2="111.78" y2="207.4" stroke="#120F0D" stroke-width="1.8"/>
<line x1="129.86" y1="217.84" x2="147.94" y2="228.28" stroke="#120F0D" stroke-width="1.8"/>
<line x1="226.3" y1="196.96" x2="208.22" y2="207.4" stroke="#120F0D" stroke-width="1.8"/>
<line x1="190.14" y1="217.84" x2="172.06" y2="228.28" stroke="#120F0D" stroke-width="1.8"/>
<line x1="93.7" y1="193.91" x2="111.78" y2="204.35" stroke="#120F0D" stroke-width="1.8"/>
<line x1="129.86" y1="214.79" x2="147.94" y2="225.23" stroke="#120F0D" stroke-width="1.8"/>
<line x1="226.3" y1="193.91" x2="208.22" y2="204.35" stroke="#120F0D" stroke-width="1.8"/>
<line x1="190.14" y1="214.79" x2="172.06" y2="225.23" stroke="#120F0D" stroke-width="1.8"/>
<line x1="93.7" y1="190.87" x2="111.78" y2="201.31" stroke="#120F0D" stroke-width="1.8"/>
<line x1="129.86" y1="211.75" x2="147.94" y2="222.19" stroke="#120F0D" stroke-width="1.8"/>
<line x1="226.3" y1="190.87" x2="208.22" y2="201.31" stroke="#120F0D" stroke-width="1.8"/>
<line x1="190.14" y1="211.75" x2="172.06" y2="222.19" stroke="#120F0D" stroke-width="1.8"/>
<polygon points="114.04,220.44 117.05,222.19 117.05,185.65 114.04,183.91" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="120.07,220.44 117.05,222.19 117.05,185.65 120.07,183.91" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="117.05,182.16 120.07,183.91 117.05,185.65 114.04,183.91" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="120.07,223.93 123.08,225.66 123.08,189.12 120.07,187.39" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="126.1,223.93 123.08,225.66 123.08,189.12 126.1,187.39" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="123.08,185.65 126.1,187.39 123.08,189.12 120.07,187.39" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="199.93,220.44 202.95,222.19 202.95,185.65 199.93,183.91" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="205.96,220.44 202.95,222.19 202.95,185.65 205.96,183.91" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="202.95,182.16 205.96,183.91 202.95,185.65 199.93,183.91" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="193.9,223.93 196.92,225.66 196.92,189.12 193.9,187.39" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="199.93,223.93 196.92,225.66 196.92,189.12 199.93,187.39" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="196.92,185.65 199.93,187.39 196.92,189.12 193.9,187.39" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="87.67,180.86 160,222.62 160,210.44 87.67,168.68" fill="#26201D" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="232.33,180.86 160,222.62 160,210.44 232.33,168.68" fill="#1D1816" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="160,126.92 232.33,168.68 160,210.44 87.67,168.68" fill="#382F2A" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="160,132.14 223.29,168.68 160,205.22 96.71,168.68" fill="#120F0D" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<line x1="160" y1="146.06" x2="199.18" y2="168.68" stroke="#B87E1E" stroke-width="1.1"/>
<line x1="199.18" y1="168.68" x2="160" y2="191.3" stroke="#B87E1E" stroke-width="1.1"/>
<line x1="160" y1="191.3" x2="120.82" y2="168.68" stroke="#F2B84B" stroke-width="1.1"/>
<line x1="120.82" y1="168.68" x2="160" y2="146.06" stroke="#F2B84B" stroke-width="1.1"/>
<polygon points="147.94,133.88 220.28,175.64 220.28,104.3 147.94,62.54" fill="#26201D" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="232.33,168.68 220.28,175.64 220.28,104.3 232.33,97.34" fill="#1D1816" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="160,55.58 232.33,97.34 220.28,104.3 147.94,62.54" fill="#382F2A" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="87.67,168.68 99.72,175.64 99.72,104.3 87.67,97.34" fill="#26201D" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="160,140.84 99.72,175.64 99.72,104.3 160,69.5" fill="#1D1816" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="147.94,62.54 160,69.5 99.72,104.3 87.67,97.34" fill="#382F2A" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="164.52,136.49 209.73,162.59 209.73,156.5 164.52,130.4" fill="#241E1B" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="205.21" cy="156.94" r="1.2" fill="#F2B84B"/>
<polygon points="155.48,136.49 110.27,162.59 110.27,156.5 155.48,130.4" fill="#1B1614" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="114.79" cy="156.94" r="1.2" fill="#34BFA3"/>
<polygon points="164.52,126.05 209.73,152.15 209.73,146.06 164.52,119.96" fill="#241E1B" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="205.21" cy="146.5" r="1.2" fill="#F2B84B"/>
<polygon points="155.48,126.05 110.27,152.15 110.27,146.06 155.48,119.96" fill="#1B1614" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="114.79" cy="146.5" r="1.2" fill="#34BFA3"/>
<polygon points="164.52,115.61 209.73,141.71 209.73,135.62 164.52,109.52" fill="#241E1B" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="205.21" cy="136.06" r="1.2" fill="#F2B84B"/>
<polygon points="155.48,115.61 110.27,141.71 110.27,135.62 155.48,109.52" fill="#1B1614" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="114.79" cy="136.06" r="1.2" fill="#34BFA3"/>
<polygon points="164.52,105.17 209.73,131.27 209.73,125.18 164.52,99.08" fill="#241E1B" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="205.21" cy="125.61" r="1.2" fill="#F2B84B"/>
<polygon points="155.48,105.17 110.27,131.27 110.27,125.18 155.48,99.08" fill="#1B1614" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="114.79" cy="125.61" r="1.2" fill="#34BFA3"/>
<polygon points="164.52,94.73 209.73,120.83 209.73,114.74 164.52,88.64" fill="#241E1B" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="205.21" cy="115.17" r="1.2" fill="#F2B84B"/>
<polygon points="155.48,94.73 110.27,120.83 110.27,114.74 155.48,88.64" fill="#1B1614" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="114.79" cy="115.17" r="1.2" fill="#34BFA3"/>
<polygon points="164.52,84.29 209.73,110.39 209.73,104.3 164.52,78.2" fill="#241E1B" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="205.21" cy="104.73" r="1.2" fill="#F2B84B"/>
<polygon points="155.48,84.29 110.27,110.39 110.27,104.3 155.48,78.2" fill="#1B1614" stroke="#3B312B" stroke-width="0.7" stroke-linejoin="round"/>
<circle cx="114.79" cy="104.73" r="1.2" fill="#34BFA3"/>
<polygon points="80.89,152.58 90.68,158.24 90.68,154.06 80.89,148.41" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,143.45 90.68,158.24 90.68,154.06 116.3,139.27" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,133.62 116.3,139.27 90.68,154.06 80.89,148.41" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,143.45 229.32,158.24 229.32,154.06 203.7,139.27" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,152.58 229.32,158.24 229.32,154.06 239.11,148.41" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,133.62 239.11,148.41 229.32,154.06 203.7,139.27" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="80.89,143.88 90.68,149.54 90.68,145.36 80.89,139.71" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,134.75 90.68,149.54 90.68,145.36 116.3,130.57" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,124.92 116.3,130.57 90.68,145.36 80.89,139.71" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,134.75 229.32,149.54 229.32,145.36 203.7,130.57" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,143.88 229.32,149.54 229.32,145.36 239.11,139.71" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,124.92 239.11,139.71 229.32,145.36 203.7,130.57" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="80.89,135.19 90.68,140.84 90.68,136.66 80.89,131.01" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,126.05 90.68,140.84 90.68,136.66 116.3,121.87" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,116.22 116.3,121.87 90.68,136.66 80.89,131.01" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,126.05 229.32,140.84 229.32,136.66 203.7,121.87" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,135.19 229.32,140.84 229.32,136.66 239.11,131.01" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,116.22 239.11,131.01 229.32,136.66 203.7,121.87" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="80.89,126.48 90.68,132.14 90.68,127.96 80.89,122.31" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,117.35 90.68,132.14 90.68,127.96 116.3,113.17" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,107.52 116.3,113.17 90.68,127.96 80.89,122.31" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,117.35 229.32,132.14 229.32,127.96 203.7,113.17" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,126.48 229.32,132.14 229.32,127.96 239.11,122.31" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,107.52 239.11,122.31 229.32,127.96 203.7,113.17" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="80.89,117.78 90.68,123.44 90.68,119.26 80.89,113.61" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,108.65 90.68,123.44 90.68,119.26 116.3,104.47" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,98.82 116.3,104.47 90.68,119.26 80.89,113.61" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,108.65 229.32,123.44 229.32,119.26 203.7,104.47" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,117.78 229.32,123.44 229.32,119.26 239.11,113.61" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,98.82 239.11,113.61 229.32,119.26 203.7,104.47" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="80.89,109.08 90.68,114.74 90.68,110.56 80.89,104.91" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,99.95 90.68,114.74 90.68,110.56 116.3,95.77" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,90.12 116.3,95.77 90.68,110.56 80.89,104.91" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,99.95 229.32,114.74 229.32,110.56 203.7,95.77" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,109.08 229.32,114.74 229.32,110.56 239.11,104.91" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,90.12 239.11,104.91 229.32,110.56 203.7,95.77" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="80.89,100.38 90.68,106.04 90.68,101.86 80.89,96.21" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="116.3,91.25 90.68,106.04 90.68,101.86 116.3,87.07" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="106.51,81.42 116.3,87.07 90.68,101.86 80.89,96.21" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="203.7,91.25 229.32,106.04 229.32,101.86 203.7,87.07" fill="#34BFA3" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="239.11,100.38 229.32,106.04 229.32,101.86 239.11,96.21" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="213.49,81.42 239.11,96.21 229.32,101.86 203.7,87.07" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.65" stroke-linejoin="round"/>
<polygon points="153.22,146.5 160,150.41 160,79.07 153.22,75.16" fill="#34BFA3" stroke="#120F0D" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="166.78,146.5 160,150.41 160,79.07 166.78,75.16" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="160,71.24 166.78,75.16 160,79.07 153.22,75.16" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="138.9,168.68 160,180.86 160,170.42 138.9,158.24" fill="#26201D" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="181.1,168.68 160,180.86 160,170.42 181.1,158.24" fill="#1D1816" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="160,146.06 181.1,158.24 160,170.42 138.9,158.24" fill="#463B34" stroke="#4F433C" stroke-width="0.9" stroke-linejoin="round"/>
<polygon points="147.94,158.24 160,165.2 160,159.98 147.94,153.02" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="172.06,158.24 160,165.2 160,159.98 172.06,153.02" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="160,146.06 172.06,153.02 160,159.98 147.94,153.02" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="160,132.14 193.15,151.28 160,170.42 126.85,151.28" fill="#34BFA3" fill-opacity="0.14" stroke="none"/>
<polygon points="155.48,135.62 160,138.23 160,94.73 155.48,92.12" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="164.52,135.62 160,138.23 160,94.73 164.52,92.12" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="160,89.51 164.52,92.12 160,94.73 155.48,92.12" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="188.63,154.76 193.15,157.37 193.15,113.87 188.63,111.26" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="197.67,154.76 193.15,157.37 193.15,113.87 197.67,111.26" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="193.15,108.65 197.67,111.26 193.15,113.87 188.63,111.26" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="122.33,154.76 126.85,157.37 126.85,113.87 122.33,111.26" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="131.37,154.76 126.85,157.37 126.85,113.87 131.37,111.26" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="126.85,108.65 131.37,111.26 126.85,113.87 122.33,111.26" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="156.99,115.61 196.17,138.23 196.17,134.75 156.99,112.13" fill="#F2B84B" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="199.18,136.49 196.17,138.23 196.17,134.75 199.18,133.01" fill="#B87E1E" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="160,110.39 199.18,133.01 196.17,134.75 156.99,112.13" fill="#FFD982" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="120.82,136.49 123.83,138.23 123.83,134.75 120.82,133.01" fill="#F2B84B" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="160,117.35 123.83,138.23 123.83,134.75 160,113.87" fill="#B87E1E" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="156.99,112.13 160,113.87 123.83,134.75 120.82,133.01" fill="#FFD982" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="156.99,137.36 196.17,159.98 196.17,157.37 156.99,134.75" fill="#F2B84B" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="199.18,158.24 196.17,159.98 196.17,157.37 199.18,155.63" fill="#B87E1E" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="160,133.01 199.18,155.63 196.17,157.37 156.99,134.75" fill="#FFD982" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="120.82,158.24 123.83,159.98 123.83,157.37 120.82,155.63" fill="#F2B84B" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="160,139.1 123.83,159.98 123.83,157.37 160,136.49" fill="#B87E1E" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="156.99,134.75 160,136.49 123.83,157.37 120.82,155.63" fill="#FFD982" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="135.89,147.8 160,161.72 160,133.88 135.89,119.96" fill="#34BFA3" stroke="#0F2C26" stroke-width="1.05" stroke-linejoin="round"/>
<polygon points="184.11,147.8 160,161.72 160,133.88 184.11,119.96" fill="#1D7F6B" stroke="#0F2C26" stroke-width="1.05" stroke-linejoin="round"/>
<polygon points="160,106.04 184.11,119.96 160,133.88 135.89,119.96" fill="#6AE4CB" stroke="#0F2C26" stroke-width="1.05" stroke-linejoin="round"/>
<polygon points="160,112.13 173.56,119.96 160,127.79 146.44,119.96" fill="#A4F6E5" stroke="#34BFA3" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="141.16,144.75 154.73,152.59 154.73,136.93 141.16,129.09" fill="#6AE4CB" stroke="#1A5F51" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="178.84,144.75 165.27,152.59 165.27,136.93 178.84,129.09" fill="#34BFA3" stroke="#124A3F" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="145.68,142.15 150.21,144.75 150.21,139.53 145.68,136.93" fill="#FFD982" stroke="#B87E1E" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="174.32,142.15 169.79,144.75 169.79,139.53 174.32,136.93" fill="#F2B84B" stroke="#B87E1E" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="155.48,192.17 160,194.78 160,182.6 155.48,179.99" fill="#26201D" stroke="#4F433C" stroke-width="0.8" stroke-linejoin="round"/>
<polygon points="164.52,192.17 160,194.78 160,182.6 164.52,179.99" fill="#1D1816" stroke="#4F433C" stroke-width="0.8" stroke-linejoin="round"/>
<polygon points="160,177.38 164.52,179.99 160,182.6 155.48,179.99" fill="#463B34" stroke="#4F433C" stroke-width="0.8" stroke-linejoin="round"/>
<polygon points="155.48,179.99 160,182.6 160,179.12 155.48,176.51" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="164.52,179.99 160,182.6 160,179.12 164.52,176.51" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="160,173.9 164.52,176.51 160,179.12 155.48,176.51" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="209.73,169.55 220.28,175.64 220.28,104.3 209.73,98.21" fill="#26201D" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="232.33,168.68 220.28,175.64 220.28,104.3 232.33,97.34" fill="#1D1816" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="221.78,91.25 232.33,97.34 220.28,104.3 209.73,98.21" fill="#463B34" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="87.67,168.68 99.72,175.64 99.72,104.3 87.67,97.34" fill="#26201D" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="110.27,169.55 99.72,175.64 99.72,104.3 110.27,98.21" fill="#1D1816" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="98.22,91.25 110.27,98.21 99.72,104.3 87.67,97.34" fill="#463B34" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="218.02,175.21 220.28,176.51 220.28,105.17 218.02,103.87" fill="#F2B84B" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="223.29,174.77 220.28,176.51 220.28,105.17 223.29,103.43" fill="#B87E1E" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="221.03,102.12 223.29,103.43 220.28,105.17 218.02,103.87" fill="#FFD982" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="96.71,174.77 99.72,176.51 99.72,105.17 96.71,103.43" fill="#F2B84B" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="101.98,175.21 99.72,176.51 99.72,105.17 101.98,103.87" fill="#B87E1E" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="98.97,102.12 101.98,103.87 99.72,105.17 96.71,103.43" fill="#FFD982" stroke="#120F0D" stroke-width="0.55" stroke-linejoin="round"/>
<polygon points="81.64,97.34 160,142.58 160,132.14 81.64,86.9" fill="#26201D" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="238.36,97.34 160,142.58 160,132.14 238.36,86.9" fill="#1D1816" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="160,41.66 238.36,86.9 160,132.14 81.64,86.9" fill="#382F2A" stroke="#4F433C" stroke-width="1.1" stroke-linejoin="round"/>
<polygon points="87.67,97.77 153.97,136.06 153.97,133.44 87.67,95.16" fill="#F2B84B" stroke="none"/>
<polygon points="232.33,97.77 166.03,136.06 166.03,133.44 232.33,95.16" fill="#B87E1E" stroke="none"/>
<polygon points="99.72,83.42 153.97,114.74 153.97,99.08 99.72,67.76" fill="#26201D" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="214.25,79.94 153.97,114.74 153.97,99.08 214.25,64.28" fill="#1D1816" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="160,32.96 214.25,64.28 153.97,99.08 99.72,67.76" fill="#463B34" stroke="#4F433C" stroke-width="1" stroke-linejoin="round"/>
<polygon points="107.26,84.29 112.53,87.33 112.53,79.5 107.26,76.46" fill="#34BFA3" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="116.3,89.51 121.57,92.55 121.57,84.72 116.3,81.68" fill="#34BFA3" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="125.34,94.73 130.62,97.77 130.62,89.94 125.34,86.9" fill="#34BFA3" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="134.38,99.95 139.66,102.99 139.66,95.16 134.38,92.12" fill="#34BFA3" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="143.42,105.17 148.7,108.21 148.7,100.38 143.42,97.34" fill="#34BFA3" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="205.21,81.68 199.93,84.73 199.93,76.9 205.21,73.85" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="196.17,86.9 190.89,89.95 190.89,82.12 196.17,79.07" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="187.12,92.12 181.85,95.17 181.85,87.34 187.12,84.29" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="178.08,97.34 172.81,100.39 172.81,92.56 178.08,89.51" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="169.04,102.56 163.77,105.61 163.77,97.78 169.04,94.73" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="128.36,63.41 160,81.68 160,72.98 128.36,54.71" fill="#26201D" stroke="#4F433C" stroke-width="0.95" stroke-linejoin="round"/>
<polygon points="191.64,63.41 160,81.68 160,72.98 191.64,54.71" fill="#1D1816" stroke="#4F433C" stroke-width="0.95" stroke-linejoin="round"/>
<polygon points="160,36.44 191.64,54.71 160,72.98 128.36,54.71" fill="#463B34" stroke="#4F433C" stroke-width="0.95" stroke-linejoin="round"/>
<polygon points="149.45,56.45 160,62.54 160,53.84 149.45,47.75" fill="#34BFA3" stroke="#120F0D" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="170.55,56.45 160,62.54 160,53.84 170.55,47.75" fill="#1D7F6B" stroke="#120F0D" stroke-width="0.7" stroke-linejoin="round"/>
<polygon points="160,41.66 170.55,47.75 160,53.84 149.45,47.75" fill="#6AE4CB" stroke="#120F0D" stroke-width="0.7" stroke-linejoin="round"/>
<line x1="212.74" y1="89.51" x2="212.74" y2="40.79" stroke="#6B5B51" stroke-width="2"/>
<polygon points="208.97,40.79 212.74,42.97 212.74,38.62 208.97,36.44" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="216.51,40.79 212.74,42.97 212.74,38.62 216.51,36.44" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="212.74,34.27 216.51,36.44 212.74,38.62 208.97,36.44" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<line x1="199.18" y1="97.34" x2="199.18" y2="59.06" stroke="#6B5B51" stroke-width="2"/>
<polygon points="195.41,59.06 199.18,61.24 199.18,56.89 195.41,54.71" fill="#F2B84B" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="202.95,59.06 199.18,61.24 199.18,56.89 202.95,54.71" fill="#B87E1E" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="199.18,52.53 202.95,54.71 199.18,56.89 195.41,54.71" fill="#FFD982" stroke="#120F0D" stroke-width="0.6" stroke-linejoin="round"/>
<polygon points="188.63,98.21 197.67,103.43 197.67,98.21 188.63,92.99" fill="#26201D" stroke="#4F433C" stroke-width="0.8" stroke-linejoin="round"/>
<polygon points="223.29,88.64 197.67,103.43 197.67,98.21 223.29,83.42" fill="#1D1816" stroke="#4F433C" stroke-width="0.8" stroke-linejoin="round"/>
<polygon points="214.25,78.2 223.29,83.42 197.67,98.21 188.63,92.99" fill="#382F2A" stroke="#4F433C" stroke-width="0.8" stroke-linejoin="round"/>
<line x1="81.64" y1="86.9" x2="160" y2="132.14" stroke="#6B5B51" stroke-width="0.95"/>
<line x1="238.36" y1="86.9" x2="160" y2="132.14" stroke="#6B5B51" stroke-width="0.95"/>
<line x1="81.64" y1="86.9" x2="160" y2="41.66" stroke="#6B5B51" stroke-width="0.95"/>
<polygon points="92.19,65.43 95.39,68.63 92.19,71.83 88.99,68.63" fill="#F2B84B"/>
<polygon points="227.81,131.55 231.01,134.75 227.81,137.95 224.61,134.75" fill="#34BFA3"/>
<polygon points="158.49,18.45 161.69,21.65 158.49,24.85 155.29,21.65" fill="#34BFA3"/>
<polygon points="169.04,179.4 172.24,182.6 169.04,185.8 165.84,182.6" fill="#F2B84B"/>
</svg>
            </Frame>
            <Vector name="TickTL" x={6} y={6} w={14} h={14} d="M0 14 L0 0 L14 0" stroke="#34BFA3" strokeWidth={1.5} />
<Vector name="TickTR" x={386} y={6} w={14} h={14} d="M0 0 L14 0 L14 14" stroke="#34BFA3" strokeWidth={1.5} />
<Vector name="TickBL" x={6} y={282} w={14} h={14} d="M0 0 L0 14 L14 14" stroke="#34BFA3" strokeWidth={1.5} />
<Vector name="TickBR" x={386} y={282} w={14} h={14} d="M0 14 L14 14 L14 0" stroke="#34BFA3" strokeWidth={1.5} />
<Vector name="TickTL2" x={10} y={10} w={6} h={6} d="M0 6 L0 0 L6 0" stroke="#34BFA3" strokeWidth={1} opacity={0.55} />
<Vector name="TickTR2" x={390} y={10} w={6} h={6} d="M0 0 L6 0 L6 6" stroke="#34BFA3" strokeWidth={1} opacity={0.55} />
<Vector name="TickBL2" x={10} y={286} w={6} h={6} d="M0 0 L0 6 L6 6" stroke="#34BFA3" strokeWidth={1} opacity={0.55} />
<Vector name="TickBR2" x={390} y={286} w={6} h={6} d="M0 6 L6 6 L6 0" stroke="#34BFA3" strokeWidth={1} opacity={0.55} />
            <Frame name="Rail5" x={12} y={66} w={38} h={14} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#34BFA3" /><Text size={9} font="Space Mono" weight="bold" color="#34BFA3">L5</Text><Rectangle w={10} h={1} bg="#34BFA3" opacity={0.65} /></Frame>
<Frame name="RailR5" x={374} y={71} w={20} h={4} flex="row" gap={3} items="center" justify="end"><Rectangle w={10} h={1} bg="#34BFA3" opacity={0.65} /><Rectangle w={4} h={4} bg="#34BFA3" /></Frame>
<Frame name="Rail4" x={12} y={104} w={38} h={14} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#34BFA3" /><Text size={9} font="Space Mono" weight="bold" color="#34BFA3">L4</Text><Rectangle w={10} h={1} bg="#34BFA3" opacity={0.65} /></Frame>
<Frame name="RailR4" x={374} y={109} w={20} h={4} flex="row" gap={3} items="center" justify="end"><Rectangle w={10} h={1} bg="#34BFA3" opacity={0.65} /><Rectangle w={4} h={4} bg="#34BFA3" /></Frame>
<Frame name="Rail3" x={12} y={142} w={38} h={14} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#34BFA3" /><Text size={9} font="Space Mono" weight="bold" color="#34BFA3">L3</Text><Rectangle w={10} h={1} bg="#34BFA3" opacity={0.65} /></Frame>
<Frame name="RailR3" x={374} y={147} w={20} h={4} flex="row" gap={3} items="center" justify="end"><Rectangle w={10} h={1} bg="#34BFA3" opacity={0.65} /><Rectangle w={4} h={4} bg="#34BFA3" /></Frame>
<Frame name="Rail2" x={12} y={180} w={38} h={14} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#34BFA3" /><Text size={9} font="Space Mono" weight="bold" color="#34BFA3">L2</Text><Rectangle w={10} h={1} bg="#34BFA3" opacity={0.65} /></Frame>
<Frame name="RailR2" x={374} y={185} w={20} h={4} flex="row" gap={3} items="center" justify="end"><Rectangle w={10} h={1} bg="#34BFA3" opacity={0.65} /><Rectangle w={4} h={4} bg="#34BFA3" /></Frame>
<Frame name="Rail1" x={12} y={218} w={38} h={14} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#34BFA3" /><Text size={9} font="Space Mono" weight="bold" color="#34BFA3">L1</Text><Rectangle w={10} h={1} bg="#34BFA3" opacity={0.65} /></Frame>
<Frame name="RailR1" x={374} y={223} w={20} h={4} flex="row" gap={3} items="center" justify="end"><Rectangle w={10} h={1} bg="#34BFA3" opacity={0.65} /><Rectangle w={4} h={4} bg="#34BFA3" /></Frame>
            <Text x={18} y={13} size={8.5} font="Space Mono" weight="bold" color="#34BFA3">PWR: 100% NOMINAL</Text>
            <Frame name="S2_RigState" x={286} y={11} px={5} py={2} bg="#122622" stroke="#34BFA3" strokeWidth={1} flex="row" gap={4} items="center">
              <Rectangle w={4} h={4} bg="#34BFA3" />
              <Text size={8} font="Space Mono" weight="bold" color="#34BFA3">LINK: ARMED</Text>
            </Frame>
            <Text x={18} y={279} size={8.5} font="Space Mono" weight="bold" color="#34BFA3">CORE: 5/5 ONLINE</Text>
            <Text x={290} y={279} size={8.5} font="IBM Plex Mono" color="#C7B9AE">SECTOR: SPAIN-1</Text>
          </Frame>

          <Frame name="S2_StackHeader" w="fill" h={16} flex="row" justify="between" items="center" pt={2}>
            <Text size={9.5} font="Space Mono" weight="bold" letterSpacing={0.6} color="#C7B9AE">TOWER STACK SLOTS</Text>
            <Text size={9} font="Space Mono" weight="bold" color="#34BFA3">[5/5] ONLINE</Text>
          </Frame>

          <Frame name="S2_StackList" w="fill" flex="col" gap={5}>
            <Frame name="StackLayer1" w="fill" h={29} bg="#16211E" stroke="#2B5C51" strokeWidth={1} rounded={2} flex="row" items="center" justify="between" pr={8} overflow="hidden"><Frame name="SL1Left" flex="row" gap={8} items="center" h="fill"><Rectangle name="SL1Bar" w={3} h={29} bg="#34BFA3" /><Text size={10} font="Space Mono" weight="bold" color="#34BFA3">[1]</Text><Text size={10} font="Space Grotesk" weight="bold" letterSpacing={0.5} color="#F2ECE1">CHASSIS</Text><Text size={9} font="IBM Plex Mono" color="#9E9086">antico.exe + win svc</Text></Frame><Frame name="SL1Badge" px={6} py={2} bg="#122622" rounded={1} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#34BFA3" /><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.4} color="#34BFA3">ONLINE</Text></Frame></Frame>
<Frame name="StackLayer2" w="fill" h={29} bg="#16211E" stroke="#2B5C51" strokeWidth={1} rounded={2} flex="row" items="center" justify="between" pr={8} overflow="hidden"><Frame name="SL2Left" flex="row" gap={8} items="center" h="fill"><Rectangle name="SL2Bar" w={3} h={29} bg="#34BFA3" /><Text size={10} font="Space Mono" weight="bold" color="#34BFA3">[2]</Text><Text size={10} font="Space Grotesk" weight="bold" letterSpacing={0.5} color="#F2ECE1">KEY CORE</Text><Text size={9} font="IBM Plex Mono" color="#9E9086">256-bit CSPRNG token</Text></Frame><Frame name="SL2Badge" px={6} py={2} bg="#122622" rounded={1} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#34BFA3" /><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.4} color="#34BFA3">ONLINE</Text></Frame></Frame>
<Frame name="StackLayer3" w="fill" h={29} bg="#16211E" stroke="#2B5C51" strokeWidth={1} rounded={2} flex="row" items="center" justify="between" pr={8} overflow="hidden"><Frame name="SL3Left" flex="row" gap={8} items="center" h="fill"><Rectangle name="SL3Bar" w={3} h={29} bg="#34BFA3" /><Text size={10} font="Space Mono" weight="bold" color="#34BFA3">[3]</Text><Text size={10} font="Space Grotesk" weight="bold" letterSpacing={0.5} color="#F2ECE1">ACL SHIELD</Text><Text size={9} font="IBM Plex Mono" color="#9E9086">tailnet identity gate</Text></Frame><Frame name="SL3Badge" px={6} py={2} bg="#122622" rounded={1} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#34BFA3" /><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.4} color="#34BFA3">ONLINE</Text></Frame></Frame>
<Frame name="StackLayer4" w="fill" h={29} bg="#16211E" stroke="#2B5C51" strokeWidth={1} rounded={2} flex="row" items="center" justify="between" pr={8} overflow="hidden"><Frame name="SL4Left" flex="row" gap={8} items="center" h="fill"><Rectangle name="SL4Bar" w={3} h={29} bg="#34BFA3" /><Text size={10} font="Space Mono" weight="bold" color="#34BFA3">[4]</Text><Text size={10} font="Space Grotesk" weight="bold" letterSpacing={0.5} color="#F2ECE1">WG ANTENNA</Text><Text size={9} font="IBM Plex Mono" color="#9E9086">spain-1.ts.net bind</Text></Frame><Frame name="SL4Badge" px={6} py={2} bg="#122622" rounded={1} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#34BFA3" /><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.4} color="#34BFA3">ONLINE</Text></Frame></Frame>
<Frame name="StackLayer5" w="fill" h={29} bg="#16211E" stroke="#2B5C51" strokeWidth={1} rounded={2} flex="row" items="center" justify="between" pr={8} overflow="hidden"><Frame name="SL5Left" flex="row" gap={8} items="center" h="fill"><Rectangle name="SL5Bar" w={3} h={29} bg="#34BFA3" /><Text size={10} font="Space Mono" weight="bold" color="#34BFA3">[5]</Text><Text size={10} font="Space Grotesk" weight="bold" letterSpacing={0.5} color="#F2ECE1">IGNITION</Text><Text size={9} font="IBM Plex Mono" color="#9E9086">/healthz probe arm</Text></Frame><Frame name="SL5Badge" px={6} py={2} bg="#122622" rounded={1} flex="row" gap={4} items="center"><Rectangle w={4} h={4} bg="#34BFA3" /><Text size={8.5} font="Space Mono" weight="bold" letterSpacing={0.4} color="#34BFA3">ONLINE</Text></Frame></Frame>
          </Frame>
        </Frame>

        <Frame name="S2_RightBay" w={440} h={552} flex="col" gap={10}>
          <Frame name="S2_Banner" w="fill" h={104} bg="#15201D" stroke="#34BFA3" strokeWidth={1} rounded={2} flex="row" overflow="hidden">
            <Rectangle name="BannerAccent" w={5} h={104} bg="#F2B84B" />
            <Frame name="BannerInner" grow={1} h="fill" px={16} py={13} flex="col" justify="between">
              <Frame name="BannerKicker" flex="row" gap={6} items="center">
                <Rectangle w={5} h={5} bg="#34BFA3" />
                <Text size={9.5} font="Space Mono" weight="bold" letterSpacing={1.0} color="#34BFA3">SECTOR CLEARED // IGNITED</Text>
              </Frame>
              <Text size={23} font="Geist Pixel" color="#F2ECE1" letterSpacing={0.5} lineHeight={27}>UNIT SPAIN-1 DEPLOYED</Text>
              <Text size={9.5} font="IBM Plex Mono" color="#C7B9AE">Scout class armed  ·  C:\work scoped  ·  Zero faults</Text>
            </Frame>
          </Frame>

          <Frame name="S2_IgnitionBay" w="fill" bg="#221D19" stroke="#382F2A" strokeWidth={1} rounded={2} p={12} flex="col" gap={8}>
            <Frame name="S2_IgnHeader" w="fill" flex="row" justify="between" items="center">
              <Text size={10} font="Space Mono" weight="bold" letterSpacing={0.6} color="#C7B9AE">IGNITION CHARGE</Text>
              <Text size={16} font="Geist Pixel" color="#34BFA3" letterSpacing={0.6}>100%</Text>
            </Frame>
            <Frame name="S2_IgnTrack" w="fill" h={24} bg="#14110F" stroke="#2B5C51" strokeWidth={1} p={2} justify="center">
              <Frame name="SegBar" w="fill" h={18} flex="row" gap={2} items="center"><Rectangle name="Seg0" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg1" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg2" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg3" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg4" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg5" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg6" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg7" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg8" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg9" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg10" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg11" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg12" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg13" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg14" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg15" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg16" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg17" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg18" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg19" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg20" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg21" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg22" grow={1} h={18} bg="#34BFA3" /><Rectangle name="Seg23" grow={1} h={18} bg="#34BFA3" /></Frame>
            </Frame>
            <Frame name="S2_IgnScale" w="fill" flex="row" justify="between" items="center">
              <Text size={8} font="IBM Plex Mono" color="#9E9086">0%</Text>
              <Text size={8} font="IBM Plex Mono" color="#9E9086">CHASSIS</Text>
              <Text size={8} font="IBM Plex Mono" color="#9E9086">KEY</Text>
              <Text size={8} font="IBM Plex Mono" color="#9E9086">ACL</Text>
              <Text size={8} font="IBM Plex Mono" color="#9E9086">WG MESH</Text>
              <Text size={8} font="Space Mono" weight="bold" color="#34BFA3">LOCKED</Text>
            </Frame>
          </Frame>

          <Frame name="S2_LootBay" w="fill" bg="#221D19" stroke="#382F2A" strokeWidth={1} rounded={2} p={12} flex="col" gap={8}>
            <Frame name="S2_LootHeader" w="fill" flex="row" justify="between" items="center">
              <Text size={10} font="Space Mono" weight="bold" letterSpacing={0.6} color="#C7B9AE">LOOT / KEY DROPS</Text>
              <Text size={9} font="Space Mono" weight="bold" color="#F2B84B">4 ARTIFACTS ACQUIRED</Text>
            </Frame>
            <Frame name="S2_LootRow" w="fill" h={96} flex="row" gap={8}>
              <Frame name="Loot_TOKENKEY" grow={1} h={96} bg="#14110F" stroke="#382F2A" strokeWidth={1} rounded={2} overflow="hidden" flex="col"><Rectangle name="RarityBar_TOKENKEY" w="fill" h={3} bg="#F2B84B" /><Frame name="SlotInner_TOKENKEY" w="fill" grow={1} px={8} pt={7} pb={7} flex="col" justify="between" items="center"><Frame name="ItemIconBox_TOKENKEY" w={32} h={32} bg="#2D2414" stroke="#F2B84B" strokeWidth={1} rounded={2} justify="center" items="center"><Vector name="ItemGlyph_TOKENKEY" w={16} h={16} d="M6 8 A3.5 3.5 0 1 1 6 7.99 M9.5 8 L15 8 L15 11 M12.5 8 L12.5 10.5" stroke="#F2B84B" strokeWidth={1.6} /></Frame><Frame name="ItemText_TOKENKEY" w="fill" flex="col" gap={1} items="center"><Text size={9.5} font="Space Mono" weight="bold" letterSpacing={0.3} color="#F2ECE1">TOKEN.KEY</Text><Text size={8} font="IBM Plex Mono" color="#9E9086">256-BIT</Text></Frame><Frame name="ItemTag_TOKENKEY" px={5} py={2} bg="#2D2414" rounded={1}><Text size={7.5} font="Space Mono" weight="bold" letterSpacing={0.3} color="#F2B84B">COPIED</Text></Frame></Frame></Frame>
              <Frame name="Loot_MCPJSON" grow={1} h={96} bg="#14110F" stroke="#382F2A" strokeWidth={1} rounded={2} overflow="hidden" flex="col"><Rectangle name="RarityBar_MCPJSON" w="fill" h={3} bg="#34BFA3" /><Frame name="SlotInner_MCPJSON" w="fill" grow={1} px={8} pt={7} pb={7} flex="col" justify="between" items="center"><Frame name="ItemIconBox_MCPJSON" w={32} h={32} bg="#122622" stroke="#34BFA3" strokeWidth={1} rounded={2} justify="center" items="center"><Vector name="ItemGlyph_MCPJSON" w={16} h={16} d="M5.5 3 L3.5 3 L3.5 6.8 L2 8 L3.5 9.2 L3.5 13 L5.5 13 M10.5 3 L12.5 3 L12.5 6.8 L14 8 L12.5 9.2 L12.5 13 L10.5 13" stroke="#34BFA3" strokeWidth={1.6} /></Frame><Frame name="ItemText_MCPJSON" w="fill" flex="col" gap={1} items="center"><Text size={9.5} font="Space Mono" weight="bold" letterSpacing={0.3} color="#F2ECE1">MCP.JSON</Text><Text size={8} font="IBM Plex Mono" color="#9E9086">30 TOOLS</Text></Frame><Frame name="ItemTag_MCPJSON" px={5} py={2} bg="#122622" rounded={1}><Text size={7.5} font="Space Mono" weight="bold" letterSpacing={0.3} color="#34BFA3">WRITTEN</Text></Frame></Frame></Frame>
              <Frame name="Loot_FLEETCFG" grow={1} h={96} bg="#14110F" stroke="#382F2A" strokeWidth={1} rounded={2} overflow="hidden" flex="col"><Rectangle name="RarityBar_FLEETCFG" w="fill" h={3} bg="#34BFA3" /><Frame name="SlotInner_FLEETCFG" w="fill" grow={1} px={8} pt={7} pb={7} flex="col" justify="between" items="center"><Frame name="ItemIconBox_FLEETCFG" w={32} h={32} bg="#122622" stroke="#34BFA3" strokeWidth={1} rounded={2} justify="center" items="center"><Vector name="ItemGlyph_FLEETCFG" w={16} h={16} d="M3 4 A1.5 1.5 0 1 1 3 3.99 M13 4 A1.5 1.5 0 1 1 13 3.99 M8 12 A1.5 1.5 0 1 1 8 11.99 M4.4 4.4 L11.6 4.4 M3.8 5.3 L7.2 10.7 M12.2 5.3 L8.8 10.7" stroke="#34BFA3" strokeWidth={1.6} /></Frame><Frame name="ItemText_FLEETCFG" w="fill" flex="col" gap={1} items="center"><Text size={9.5} font="Space Mono" weight="bold" letterSpacing={0.3} color="#F2ECE1">FLEET.CFG</Text><Text size={8} font="IBM Plex Mono" color="#9E9086">PEER #02</Text></Frame><Frame name="ItemTag_FLEETCFG" px={5} py={2} bg="#122622" rounded={1}><Text size={7.5} font="Space Mono" weight="bold" letterSpacing={0.3} color="#34BFA3">SYNCED</Text></Frame></Frame></Frame>
              <Frame name="Loot_LIVEUI" grow={1} h={96} bg="#14110F" stroke="#382F2A" strokeWidth={1} rounded={2} overflow="hidden" flex="col"><Rectangle name="RarityBar_LIVEUI" w="fill" h={3} bg="#F2B84B" /><Frame name="SlotInner_LIVEUI" w="fill" grow={1} px={8} pt={7} pb={7} flex="col" justify="between" items="center"><Frame name="ItemIconBox_LIVEUI" w={32} h={32} bg="#2D2414" stroke="#F2B84B" strokeWidth={1} rounded={2} justify="center" items="center"><Vector name="ItemGlyph_LIVEUI" w={16} h={16} d="M2 3 L14 3 L14 13 L2 13 Z M2 6 L14 6 M5 9.2 L7 10.7 L5 12 M8.5 11.5 L11.5 11.5" stroke="#F2B84B" strokeWidth={1.6} /></Frame><Frame name="ItemText_LIVEUI" w="fill" flex="col" gap={1} items="center"><Text size={9.5} font="Space Mono" weight="bold" letterSpacing={0.3} color="#F2ECE1">LIVE /UI</Text><Text size={8} font="IBM Plex Mono" color="#9E9086">PORT 8765</Text></Frame><Frame name="ItemTag_LIVEUI" px={5} py={2} bg="#2D2414" rounded={1}><Text size={7.5} font="Space Mono" weight="bold" letterSpacing={0.3} color="#F2B84B">READY</Text></Frame></Frame></Frame>
            </Frame>
          </Frame>

          <Frame name="S2_TelemetryBay" w="fill" bg="#14110F" stroke="#382F2A" strokeWidth={1} rounded={2} p={12} flex="col" gap={8}>
            <Frame name="S2_TelHeader" w="fill" flex="row" justify="between" items="center">
              <Text size={10} font="Space Mono" weight="bold" letterSpacing={0.6} color="#C7B9AE">COMBAT TELEMETRY</Text>
              <Frame name="S2_LiveDot" flex="row" gap={5} items="center">
                <Rectangle w={5} h={5} bg="#34BFA3" />
                <Text size={8.5} font="Space Mono" weight="bold" color="#34BFA3">LIVE PROBE</Text>
              </Frame>
            </Frame>
            <Frame name="S2_TelHero" w="fill" h={38} bg="#181513" stroke="#2B5C51" strokeWidth={1} rounded={1} px={12} flex="row" justify="between" items="center">
              <Text size={14} font="Space Mono" weight="bold" color="#34BFA3">200 OK</Text>
              <Text size={14} font="Space Mono" color="#9E9086">·</Text>
              <Text size={14} font="Space Mono" weight="bold" color="#F2B84B">14ms</Text>
              <Text size={14} font="Space Mono" color="#9E9086">·</Text>
              <Text size={12.5} font="Space Mono" weight="bold" letterSpacing={0.4} color="#F2ECE1">30 TOOLS ARMED</Text>
            </Frame>
            <Frame name="S2_TelGrid" w="fill" flex="row" gap={8}>
              <Frame name="S2_K1" grow={1} bg="#1B1714" stroke="#382F2A" strokeWidth={1} px={9} py={6} flex="col" gap={2}>
                <Text size={7.5} font="IBM Plex Mono" color="#9E9086">ENDPOINT</Text>
                <Text size={9} font="Space Mono" weight="bold" color="#F2ECE1">spain-1.ts.net</Text>
              </Frame>
              <Frame name="S2_K2" w={136} bg="#1B1714" stroke="#382F2A" strokeWidth={1} px={9} py={6} flex="col" gap={2}>
                <Text size={7.5} font="IBM Plex Mono" color="#9E9086">CHASSIS</Text>
                <Text size={9} font="Space Mono" weight="bold" color="#F2B84B">SCOUT // C:\work</Text>
              </Frame>
              <Frame name="S2_K3" w={114} bg="#1B1714" stroke="#382F2A" strokeWidth={1} px={9} py={6} flex="col" gap={2}>
                <Text size={7.5} font="IBM Plex Mono" color="#9E9086">DAEMON</Text>
                <Text size={9} font="Space Mono" weight="bold" color="#34BFA3">PID 4820 · UP</Text>
              </Frame>
            </Frame>
          </Frame>

          <Frame name="S2_Actions" w="fill" grow={1} flex="row" gap={10} items="end">
            <Frame name="S2_OpenBevel" grow={1} h={48} bg="#1A7562" rounded={2} pb={4}>
              <Frame name="S2_OpenBtn" w="fill" h={44} bg="#34BFA3" rounded={2} px={14} flex="row" justify="between" items="center">
                <Text size={13.5} font="Space Grotesk" weight="bold" letterSpacing={0.9} color="#181412">OPEN /UI CONSOLE</Text>
                <Vector name="OpenArrow" w={13} h={13} d="M2 11 L11 2 M5 2 L11 2 L11 8" stroke="#181412" strokeWidth={2} />
              </Frame>
            </Frame>
            <Frame name="S2_CopyBevel" w={164} h={48} bg="#3D342E" rounded={2} pb={4}>
              <Frame name="S2_CopyBtn" w="fill" h={44} bg="#2A2420" stroke="#5A4D45" strokeWidth={1} rounded={2} justify="center" items="center">
                <Text size={12} font="Space Grotesk" weight="bold" letterSpacing={0.7} color="#F2ECE1">COPY MCP JSON</Text>
              </Frame>
            </Frame>
          </Frame>
        </Frame>
      </Frame>
    </Frame>
  </Frame>

  <Frame name="ShowcaseFooter" w="fill" h={16} flex="row" justify="between" items="center">
    <Text size={8.5} font="IBM Plex Mono" color="#9E9086">PALETTE: BASALT #181412  ·  CLAY #221D19  ·  GOLD #F2B84B  ·  TEAL #34BFA3  ·  CHALK #F2ECE1</Text>
    <Text size={8.5} font="IBM Plex Mono" color="#9E9086">FONTS: GEIST PIXEL  ·  SPACE GROTESK  ·  SPACE MONO  ·  IBM PLEX MONO</Text>
  </Frame>
</Frame>