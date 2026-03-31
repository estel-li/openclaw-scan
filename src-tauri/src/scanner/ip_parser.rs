use ipnetwork::IpNetwork;
use std::net::IpAddr;

pub fn parse_ip_range(input: &str) -> Result<Vec<String>, String> {
    let input = input.trim();

    if input.is_empty() {
        return Err("IP range cannot be empty".to_string());
    }

    if input.contains('/') {
        parse_cidr(input)
    } else if input.contains('-') {
        parse_range(input)
    } else {
        validate_ip(input)?;
        Ok(vec![input.to_string()])
    }
}

fn parse_cidr(input: &str) -> Result<Vec<String>, String> {
    let network: IpNetwork = input.parse().map_err(|e| format!("Invalid CIDR notation: {}", e))?;

    let ips: Vec<String> = network.iter().map(|ip| ip.to_string()).collect();
    Ok(ips)
}

fn parse_range(input: &str) -> Result<Vec<String>, String> {
    let parts: Vec<&str> = input.split('-').collect();
    if parts.len() != 2 {
        return Err("Invalid range format. Use: 192.168.1.1-192.168.1.254 or 192.168.1.1-254".to_string());
    }

    let start_ip = parts[0].trim();
    let end_part = parts[1].trim();

    validate_ip(start_ip)?;

    let start = start_ip.parse::<IpAddr>().map_err(|_| "Invalid start IP")?;

    let end_ip: IpAddr = if end_part.contains('.') {
        end_part.parse().map_err(|_| "Invalid end IP")?
    } else {
        match start {
            IpAddr::V4(s) => {
                let parts: [u8; 4] = s.octets();
                let last_octet: u8 = end_part.parse().map_err(|_| "Invalid end octet")?;
                IpAddr::V4(std::net::Ipv4Addr::new(parts[0], parts[1], parts[2], last_octet))
            }
            IpAddr::V6(_) => return Err("IPv6 range with short notation not supported".to_string()),
        }
    };

    if start.is_ipv4() != end_ip.is_ipv4() {
        return Err("Start and end IPs must be of the same type".to_string());
    }

    let start_u32 = ipv4_to_u32(start);
    let end_u32 = ipv4_to_u32(end_ip);

    if start_u32 > end_u32 {
        return Err("Start IP must be less than or equal to end IP".to_string());
    }

    let ips: Vec<String> = (start_u32..=end_u32)
        .map(|n| u32_to_ipv4(n).to_string())
        .collect();

    Ok(ips)
}

fn validate_ip(ip: &str) -> Result<(), String> {
    ip.parse::<IpAddr>().map_err(|_| format!("Invalid IP address: {}", ip))?;
    Ok(())
}

fn ipv4_to_u32(ip: IpAddr) -> u32 {
    match ip {
        IpAddr::V4(v4) => u32::from(v4),
        IpAddr::V6(_) => 0,
    }
}

fn u32_to_ipv4(n: u32) -> IpAddr {
    IpAddr::V4(std::net::Ipv4Addr::from(n))
}
