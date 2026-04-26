use std::net::{UdpSocket, SocketAddrV4};

// const LIFX_PORT: u16 = 5353;
const LIFX_PORT: u16 = 56700;
const DEFAULT_HUE: u16 = 0;
const DEFAULT_SATURATION: u16 = 0xFFFF;
const DEFAULT_BRIGHTNESS: u16 = 0x7FFF;
const DEFAULT_KELVIN: u16 = 3500;

pub struct LifxLight {
  mac: [u8; 6],
  ip: String,
}

impl LifxLight {
  pub fn new(mac: [u8; 6], ip: &str) -> Self {
    Self {
      mac,
      ip: ip.to_string(),
    }
  }
}

pub struct LifxCommandBuilder<'a> {
  target: &'a LifxLight,
  power: Option<bool>,
  hue: Option<u16>,
  saturation: Option<u16>,
  brightness: Option<u16>,
  kelvin: Option<u16>,
}

impl<'a> LifxCommandBuilder<'a> {
  pub fn new(target: &'a LifxLight) -> Self {
    Self {
      target,
      power: None,
      hue: None,
      saturation: None,
      brightness: None,
      kelvin: None,
    }
  }

  pub fn power(mut self, on: bool) -> Self {
    self.power = Some(on);
    self
  }

  pub fn hue(mut self, degrees: f32) -> Self {
    self.hue = Some((degrees / 360.0 * 65535.0) as u16);
    self
  }

  pub fn saturation(mut self, percent: f32) -> Self {
    self.saturation = Some((percent.clamp(0.0, 1.0) * 65535.0) as u16);
    self
  }

  pub fn brightness(mut self, percent: f32) -> Self {
    self.brightness = Some((percent.clamp(0.0, 1.0) * 65535.0) as u16);
    self
  }

  pub fn temperature(mut self, kelvin: u16) -> Self {
    self.kelvin = Some(kelvin.clamp(2500, 9000));
    self
  }

  pub fn send(self) -> std::io::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    let addr = SocketAddrV4::new(self.target.ip.parse().unwrap(), LIFX_PORT);

    // Send color command if any color parameters are set
    if self.hue.is_some() || self.saturation.is_some() || 
       self.brightness.is_some() || self.kelvin.is_some() {
      
      let packet = self.build_color_packet();
      socket.send_to(&packet, &addr)?;
    }

    // Send power command if set
    if let Some(power_on) = self.power {
      let packet = self.build_power_packet(power_on);
      socket.send_to(&packet, &addr)?;
    }

    Ok(())
  }

  fn build_color_packet(&self) -> Vec<u8> {
    let mut packet = Vec::with_capacity(49);
    
    // Frame header
    packet.extend(&49u16.to_le_bytes());
    packet.extend(&0x1400u16.to_le_bytes());
    packet.extend(&0x12345678u32.to_le_bytes());

    // Frame address
    packet.extend(&self.target.mac);
    packet.extend(&[0u8; 8]);
    packet.extend(&[0, 1]); // res_required + sequence

    // Protocol header
    packet.extend(&[0u8; 8]);
    packet.extend(&102u16.to_le_bytes());
    packet.extend(&[0u8; 2]);

    // Payload
    packet.push(0); // Reserved
    packet.extend(&self.hue.unwrap_or(DEFAULT_HUE).to_le_bytes());
    packet.extend(&self.saturation.unwrap_or(DEFAULT_SATURATION).to_le_bytes());
    packet.extend(&self.brightness.unwrap_or(DEFAULT_BRIGHTNESS).to_le_bytes());
    packet.extend(&self.kelvin.unwrap_or(DEFAULT_KELVIN).to_le_bytes());
    packet.extend(&0u32.to_le_bytes());

    packet
  }

  // fn build_power_packet(&self, power_on: bool) -> Vec<u8> {
  //   let mut packet = Vec::with_capacity(42);

  //   // Frame header (8 bytes)
  //   packet.extend(&42u16.to_le_bytes());
  //   packet.extend(&0x1400u16.to_le_bytes()); // Tagged + origin
  //   packet.extend(&0x12345678u32.to_le_bytes()); // Source identifier

  //   // Frame address (16 bytes)
  //   packet.extend(&self.target.mac);
  //   packet.extend(&[0u8; 8]); // Reserved
  //   packet.extend(&[0x02, 1]); // ACK_REQUIRED (0x02) + sequence=1

  //   // Protocol header (12 bytes)
  //   packet.extend(&0x3400u16.to_le_bytes()); // Protocol version (0x3400)
  //   packet.extend(&[0u8; 6]);
  //   packet.extend(&117u16.to_le_bytes()); // SetPower command
  //   packet.extend(&[0u8; 2]);

  //   // Payload (6 bytes)
  //   let level: u16 = if power_on { 0xFFFF } else { 0x0000 };
  //   packet.extend(&level.to_le_bytes());
  //   packet.extend(&0u32.to_le_bytes()); // Duration

  //   packet
  // }

  fn build_power_packet(&self, power_on: bool) -> Vec<u8> {
    let mut packet = Vec::with_capacity(44); // Increased to 44 bytes

    // Frame Header (8 bytes)
    packet.extend(&44u16.to_le_bytes()); // Updated packet size
    packet.extend(&0x1400u16.to_le_bytes()); // Tagged + origin flags
    packet.extend(&0x12345678u32.to_le_bytes()); // Source identifier

    // Frame Address (16 bytes)
    packet.extend(&self.target.mac);
    packet.extend(&[0u8; 8]); // Reserved
    packet.extend(&[0x02, 1]); // ACK_REQUIRED + sequence=1

    // Protocol Header (12 bytes)
    packet.extend(&0x3400u16.to_le_bytes()); // Protocol version
    packet.extend(&[0u8; 6]);
    packet.extend(&117u16.to_le_bytes()); // SetPower command
    packet.extend(&[0u8; 2]);

    // Payload + Padding (8 bytes)
    let level: u16 = if power_on { 0xFFFF } else { 0x0000 };
    packet.extend(&level.to_le_bytes()); // 2 bytes
    packet.extend(&0u32.to_le_bytes()); // Duration (4 bytes)
    packet.extend(&[0u8; 2]); // REQUIRED PADDING (2 bytes)

    packet
  }
}

// Example usage
pub fn main() -> std::io::Result<()> {
  let lights = vec![
    LifxLight::new([0xD0, 0x73, 0xD5, 0x6D, 0x79, 0xB9], "192.168.1.161"),
    LifxLight::new([0xD0, 0x73, 0xD5, 0x6C, 0x0E, 0x27], "192.168.1.167"),
    LifxLight::new([0xD0, 0x73, 0xD5, 0x70, 0x70, 0xA2], "192.168.1.232"),
  ];

  LifxCommandBuilder::new(&lights[0])
    .power(true)
    .send()?;
  // Turn on light with default settings
  for light in lights.into_iter() {
    LifxCommandBuilder::new(&light)
    .power(true)
    // .power(false)
    .send()?;
  }
    
  Ok(())
}