import React, { useState } from 'react';
import { Layout, Menu, Button, Typography, Space, Breadcrumb, Avatar, Badge } from 'antd';
import {
    DashboardOutlined,
    LinkOutlined,
    SafetyOutlined,
    SettingOutlined,
    MenuUnfoldOutlined,
    MenuFoldOutlined,
    BellOutlined,
    UserOutlined,
    SecurityScanOutlined,
    GlobalOutlined,
    InfoCircleOutlined,
} from '@ant-design/icons';
import { useNavigate, useLocation } from 'react-router-dom';
import styled from 'styled-components';

const { Header, Sider, Content } = Layout;
const { Title, Text } = Typography;

const StyledLayout = styled(Layout)`
  min-height: 100vh;
`;

const Logo = styled.div`
  height: 64px;
  display: flex;
  align-items: center;
  padding: 0 24px;
  background: #001529;
  overflow: hidden;
  transition: all 0.2s;

  ${props => props.$collapsed && `
    padding: 0 8px;
    .logo-text {
      display: none;
    }
  `}

  .logo-icon {
    font-size: 24px;
    color: #1890ff;
    margin-right: 12px;
  }

  
  .logo-text {
    font-size: 18px;
    font-weight: 700;
    color: white;
    white-space: nowrap;
    opacity: ${props => props.collapsed ? 0 : 1};
  }
`;

const HeaderWrapper = styled(Header)`
  background: #fff;
  padding: 0 24px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  box-shadow: 0 1px 4px rgba(0, 21, 41, 0.08);
  z-index: 10;
`;

const ContentWrapper = styled(Content)`
  margin: 24px 16px;
  padding: 24px;
  background: #f0f2f5;
  min-height: 280px;
  overflow-y: auto;
`;

const MainLayout = ({ children }) => {
    const [collapsed, setCollapsed] = useState(false);
    const navigate = useNavigate();
    const location = useLocation();

    const menuItems = [
        {
            key: '/dashboard',
            icon: <DashboardOutlined />,
            label: 'Dashboard',
        },
        {
            key: '/connections',
            icon: <LinkOutlined />,
            label: 'Connections',
        },
        {
            key: '/rules',
            icon: <SafetyOutlined />,
            label: 'Firewall Rules',
        },
        {
            key: '/ids',
            icon: <SecurityScanOutlined />,
            label: 'IDS/IPS',
        },
        {
            key: '/vpn',
            icon: <GlobalOutlined />,
            label: 'VPN',
        },
        {
            key: '/monitoring',
            icon: <SettingOutlined />,
            label: 'Monitoring',
        },
        {
            key: '/logs',
            icon: <InfoCircleOutlined />,
            label: 'Logs',
        },
        {
            key: '/settings',
            icon: <SettingOutlined />,
            label: 'Settings',
        },
    ];

    const breadcrumbItems = location.pathname.split('/').filter(i => i).map(item => ({
        title: item.charAt(0).toUpperCase() + item.slice(1),
    }));

    return (
        <StyledLayout>
            <Sider trigger={null} collapsible collapsed={collapsed} theme="dark">
                <Logo $collapsed={collapsed}>
                    <SettingOutlined className="logo-icon" />
                    <div className="logo-text">NetFirewall</div>
                </Logo>
                <Menu
                    theme="dark"
                    mode="inline"
                    selectedKeys={[location.pathname]}
                    items={menuItems}
                    onClick={({ key }) => navigate(key)}
                />
            </Sider>
            <Layout>
                <HeaderWrapper>
                    <Button
                        type="text"
                        icon={collapsed ? <MenuUnfoldOutlined /> : <MenuFoldOutlined />}
                        onClick={() => setCollapsed(!collapsed)}
                        style={{ fontSize: '16px', width: 64, height: 64 }}
                    />
                    <Space size="large">
                        <Badge count={5} size="small">
                            <Button type="text" icon={<BellOutlined />} />
                        </Badge>
                        <Space>
                            <Avatar icon={<UserOutlined />} />
                            <Text strong>Admin User</Text>
                        </Space>
                    </Space>
                </HeaderWrapper>
                <ContentWrapper>
                    <Breadcrumb style={{ marginBottom: '16px' }} items={[{ title: 'Home' }, ...breadcrumbItems]} />
                    {children}
                </ContentWrapper>
            </Layout>
        </StyledLayout>
    );
};

export default MainLayout;
